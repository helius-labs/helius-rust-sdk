use helius::error::{HeliusError, Result};
use helius::optimized_transaction::{sender_fast_url, SENDER_FAST_URL};
use helius::types::{ApiKey, Cluster, SenderSendOptions, SmartTransactionConfig, Timeout};
use helius::{Helius, HeliusBuilder};
use solana_sdk::{
    hash::Hash,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
};
use solana_system_interface::instruction as system_instruction;
use solana_transaction::Transaction;
use std::sync::Arc;

#[test]
fn test_sender_fast_url_targets_the_mainnet_gateway() {
    assert_eq!(SENDER_FAST_URL, "https://mainnet.helius-rpc.com/fast");

    let key = ApiKey::new("test-key").unwrap();
    assert_eq!(
        sender_fast_url(&key, false, false).as_str(),
        "https://mainnet.helius-rpc.com/fast?api-key=test-key"
    );
}

#[test]
fn test_sender_fast_url_selects_swqos_only_with_the_query_not_the_path() {
    let key = ApiKey::new("test-key").unwrap();
    assert_eq!(
        sender_fast_url(&key, true, false).as_str(),
        "https://mainnet.helius-rpc.com/fast?swqos_only=true&api-key=test-key"
    );
    assert_eq!(
        sender_fast_url(&key, true, true).as_str(),
        "https://mainnet.helius-rpc.com/fast?swqos_only=true&mev-protect=true&api-key=test-key"
    );
}

/// A signed (but never sent) legacy transaction for the send paths, which must fail before
/// any request.
fn dummy_transaction() -> Transaction {
    let payer = Keypair::new();
    let ix = system_instruction::transfer(&payer.pubkey(), &Pubkey::new_unique(), 1);
    Transaction::new_signed_with_payer(&[ix], Some(&payer.pubkey()), &[&payer], Hash::new_unique())
}

fn smart_config() -> SmartTransactionConfig {
    let payer = Keypair::new();
    let ix = system_instruction::transfer(&payer.pubkey(), &Pubkey::new_unique(), 1);
    SmartTransactionConfig::new(vec![ix], vec![Arc::new(payer)], Timeout::default())
}

fn expect_invalid_input(result: Result<impl std::fmt::Debug>, expected: &str) {
    match result {
        Err(HeliusError::InvalidInput(msg)) => {
            assert!(msg.contains(expected), "expected {expected:?} in {msg:?}")
        }
        other => panic!("expected InvalidInput containing {expected:?}, got {other:?}"),
    }
}

/// Every Sender entry point on a devnet client fails before building, signing or sending.
#[tokio::test(flavor = "multi_thread")]
async fn test_sender_rejects_devnet_clients() {
    let helius = Helius::new("test-key", Cluster::Devnet).unwrap();
    let expected = "Sender is only available on mainnet";

    expect_invalid_input(
        helius
            .send_smart_transaction_with_sender(smart_config(), SenderSendOptions::new())
            .await,
        expected,
    );
    expect_invalid_input(
        helius
            .send_and_confirm_via_sender(&dummy_transaction(), 0, SenderSendOptions::new())
            .await,
        expected,
    );
    expect_invalid_input(
        helius
            .send_bundle_with_sender(&[dummy_transaction()], 0, SenderSendOptions::new())
            .await,
        expected,
    );
}

/// A custom URL defaults the cluster to devnet, so Sender says how to mark it as mainnet.
#[tokio::test(flavor = "multi_thread")]
async fn test_sender_on_a_custom_url_needs_an_explicit_mainnet_cluster() {
    let helius = HeliusBuilder::new()
        .with_api_key("test-key")
        .unwrap()
        .with_custom_url("http://127.0.0.1:9")
        .unwrap()
        .build()
        .await
        .unwrap();

    expect_invalid_input(
        helius
            .send_and_confirm_via_sender(&dummy_transaction(), 0, SenderSendOptions::new())
            .await,
        "with_cluster(Cluster::MainnetBeta)",
    );
}

/// The gateway rejects keyless requests, so a mainnet client without a key fails up front.
#[tokio::test(flavor = "multi_thread")]
async fn test_sender_requires_an_api_key() {
    let helius = HeliusBuilder::new()
        .with_custom_url("http://127.0.0.1:9")
        .unwrap()
        .with_cluster(Cluster::MainnetBeta)
        .build()
        .await
        .unwrap();
    let expected = "API key is required for Sender";

    expect_invalid_input(
        helius
            .send_smart_transaction_with_sender(smart_config(), SenderSendOptions::new())
            .await,
        expected,
    );
    expect_invalid_input(
        helius
            .send_and_confirm_via_sender(&dummy_transaction(), 0, SenderSendOptions::new())
            .await,
        expected,
    );
    expect_invalid_input(
        helius
            .send_bundle_with_sender(&[dummy_transaction()], 0, SenderSendOptions::new())
            .await,
        expected,
    );
}
