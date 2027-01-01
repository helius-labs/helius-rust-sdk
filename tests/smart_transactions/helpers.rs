use std::sync::Arc;

use helius::client::Helius;
use helius::config::Config;
use helius::rpc_client::RpcClient;
use helius::types::*;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use mockito::Server;
use reqwest::Client;
use solana_commitment_config::CommitmentConfig;
use solana_transaction::versioned::VersionedTransaction;

/// Creates a mockito server and a Helius client wired to it.
/// Both the Helius HTTP handler and the Solana RPC client point at the mockito server.
pub async fn setup_mock() -> (Server, Helius) {
    setup_mock_with_commitment(None).await
}

/// Like [`setup_mock`], with the Solana RPC client at the given commitment (`None` keeps the
/// client default, `finalized`), as `HeliusBuilder::with_commitment` and `Helius::new_async` build it.
pub async fn setup_mock_with_commitment(commitment: Option<CommitmentConfig>) -> (Server, Helius) {
    setup_mock_on(Cluster::Devnet, commitment).await
}

/// Like [`setup_mock`], on a mainnet cluster: Sender is mainnet only, so tests that reach past
/// Sender's mainnet check need this one.
pub async fn setup_mock_mainnet() -> (Server, Helius) {
    setup_mock_on(Cluster::MainnetBeta, None).await
}

async fn setup_mock_on(cluster: Cluster, commitment: Option<CommitmentConfig>) -> (Server, Helius) {
    let server = Server::new_with_opts_async(mockito::ServerOpts::default()).await;
    let url = server.url();

    let config = Arc::new(Config {
        api_key: Some(ApiKey::new("fake_api_key").unwrap()),
        cluster,
        endpoints: HeliusEndpoints {
            api: url.to_string(),
            rpc: url.to_string(),
        },
        custom_url: None,
    });

    let client = Client::new();
    let rpc_client = Arc::new(match commitment {
        Some(commitment) => {
            RpcClient::new_with_commitment(Arc::new(client.clone()), Arc::clone(&config), commitment).unwrap()
        }
        None => RpcClient::new(Arc::new(client.clone()), Arc::clone(&config)).unwrap(),
    });
    let helius = Helius {
        config,
        client,
        rpc_client,
        async_rpc_client: None,
        ws_client: None,
    };

    (server, helius)
}

/// Mocks `getLatestBlockhash` with commitment support (returns blockhash + lastValidBlockHeight).
pub fn mock_latest_blockhash(server: &mut Server) {
    server
        .mock("POST", mockito::Matcher::Any)
        .match_body(mockito::Matcher::Regex("getLatestBlockhash".to_string()))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(
            r#"{"jsonrpc":"2.0","result":{"context":{"slot":1},"value":{"blockhash":"EkSnNWid2cvwEVnVx9aBqawnmiCNiDgp3gUdkDPTKN1N","lastValidBlockHeight":200}},"id":1}"#,
        )
        .create();
}

/// Mocks `getPriorityFeeEstimate` JSON-RPC call (Helius HTTP endpoint).
pub fn mock_priority_fee_estimate(server: &mut Server) {
    server
        .mock("POST", mockito::Matcher::Any)
        .match_body(mockito::Matcher::Regex("getPriorityFeeEstimate".to_string()))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(r#"{"jsonrpc":"2.0","result":{"priorityFeeEstimate":1000.0},"id":"1"}"#)
        .create();
}

/// Mocks `getPriorityFeeEstimate` like a node: decodes the base58 preflight transaction and
/// rejects a draft that fails deserialization or lacks a signature slot for any required signer.
pub fn mock_priority_fee_estimate_decoding_draft(server: &mut Server) {
    server
        .mock("POST", mockito::Matcher::Any)
        .match_body(mockito::Matcher::Regex("getPriorityFeeEstimate".to_string()))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body_from_request(|request| {
            let body: serde_json::Value = serde_json::from_slice(request.body().unwrap()).unwrap();
            let draft_b58 = body["params"][0]["transaction"].as_str().unwrap();
            let draft = solana_sdk::bs58::decode(draft_b58).into_vec().unwrap();
            let decodes = wincode::deserialize::<VersionedTransaction>(&draft).is_ok_and(|tx| tx.sanitize().is_ok());

            if decodes {
                br#"{"jsonrpc":"2.0","result":{"priorityFeeEstimate":1000.0},"id":"1"}"#.to_vec()
            } else {
                br#"{"jsonrpc":"2.0","error":{"code":-32602,"message":"failed to deserialize transaction"},"id":"1"}"#
                    .to_vec()
            }
        })
        .create();
}

/// Mocks `simulateTransaction` to return a successful result with compute units consumed.
pub fn mock_simulate_transaction(server: &mut Server, units_consumed: u64) {
    server
        .mock("POST", mockito::Matcher::Any)
        .match_body(mockito::Matcher::Regex("simulateTransaction".to_string()))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(format!(
            r#"{{"jsonrpc":"2.0","result":{{"context":{{"slot":1}},"value":{{"err":null,"logs":[],"accounts":null,"unitsConsumed":{},"returnData":null}}}},"id":1}}"#,
            units_consumed
        ))
        .create();
}

/// Mocks `simulateTransaction` like a node: a draft that does not decode, or lacks a signature slot
/// for a required signer, is an RPC error.
pub fn mock_simulate_transaction_decoding_draft(server: &mut Server) {
    server
        .mock("POST", mockito::Matcher::Any)
        .match_body(mockito::Matcher::Regex("simulateTransaction".to_string()))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body_from_request(|request| {
            let body: serde_json::Value = serde_json::from_slice(request.body().unwrap()).unwrap();
            let draft = STANDARD.decode(body["params"][0].as_str().unwrap()).unwrap();
            let decodes = wincode::deserialize::<VersionedTransaction>(&draft).is_ok_and(|tx| tx.sanitize().is_ok());

            if decodes {
                br#"{"jsonrpc":"2.0","result":{"context":{"slot":1},"value":{"err":null,"logs":[],"accounts":null,"unitsConsumed":50000,"returnData":null}},"id":1}"#.to_vec()
            } else {
                br#"{"jsonrpc":"2.0","error":{"code":-32602,"message":"failed to deserialize transaction"},"id":1}"#.to_vec()
            }
        })
        .create();
}

/// Mocks `simulateTransaction` returning a **failed** simulation (`err` set, `unitsConsumed: 0`),
/// mirroring what the RPC returns for e.g. an unsupported transaction version.
pub fn mock_simulate_transaction_failed(server: &mut Server) {
    server
        .mock("POST", mockito::Matcher::Any)
        .match_body(mockito::Matcher::Regex("simulateTransaction".to_string()))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(
            r#"{"jsonrpc":"2.0","result":{"context":{"slot":1},"value":{"err":"UnsupportedVersion","logs":[],"accounts":null,"unitsConsumed":0,"returnData":null}},"id":1}"#,
        )
        .create();
}
