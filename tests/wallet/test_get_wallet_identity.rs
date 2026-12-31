use helius::config::Config;
use helius::error::Result;
use helius::rpc_client::RpcClient;
use helius::types::{ApiKey, Cluster, HeliusEndpoints, Identity};
use helius::Helius;
use mockito::Server;
use reqwest::Client;
use std::sync::Arc;

#[tokio::test]
async fn test_get_wallet_identity_success() {
    let mut server: Server = Server::new_with_opts_async(mockito::ServerOpts::default()).await;
    let url: String = format!("{}/", server.url());

    let mock_response: Identity = Identity {
        address: "HXsKP7wrBWaQ8T2Vtjry3Nj3oUgwYcqq9vrHDM12G664".to_string(),
        entity_type: "exchange".to_string(),
        name: "Binance 1".to_string(),
        category: "Centralized Exchange".to_string(),
        tags: vec!["Centralized Exchange".to_string()],
    };

    server
        .mock(
            "GET",
            "/v1/wallet/HXsKP7wrBWaQ8T2Vtjry3Nj3oUgwYcqq9vrHDM12G664/identity?api-key=fake_api_key",
        )
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(serde_json::to_string(&mock_response).unwrap())
        .create();

    let config: Arc<Config> = Arc::new(Config {
        api_key: Some(ApiKey::new("fake_api_key").unwrap()),
        cluster: Cluster::MainnetBeta,
        endpoints: HeliusEndpoints {
            api: url.to_string(),
            rpc: url.to_string(),
        },
        custom_url: None,
    });

    let client: Client = Client::new();
    let rpc_client: Arc<RpcClient> = Arc::new(RpcClient::new(Arc::new(client.clone()), Arc::clone(&config)).unwrap());
    let helius: Helius = Helius {
        config,
        client,
        rpc_client,
        async_rpc_client: None,
        ws_client: None,
    };

    let response: Result<Identity> = helius
        .get_wallet_identity("HXsKP7wrBWaQ8T2Vtjry3Nj3oUgwYcqq9vrHDM12G664")
        .await;

    assert!(response.is_ok(), "The API call failed: {:?}", response.err());

    let identity: Identity = response.unwrap();
    assert_eq!(identity.address, "HXsKP7wrBWaQ8T2Vtjry3Nj3oUgwYcqq9vrHDM12G664");
    assert_eq!(identity.name, "Binance 1");
    assert_eq!(identity.entity_type, "exchange");
    assert_eq!(identity.category, "Centralized Exchange");
}

#[tokio::test]
async fn test_get_wallet_identity_not_found() {
    let mut server: Server = Server::new_with_opts_async(mockito::ServerOpts::default()).await;
    let url: String = format!("{}/", server.url());

    server
        .mock("GET", "/v1/wallet/UnknownAddress123/identity?api-key=fake_api_key")
        .with_status(404)
        .with_header("Content-Type", "application/json")
        .with_body(r#"{"error":"No identity information available for this address","code":404}"#)
        .create();

    let config: Arc<Config> = Arc::new(Config {
        api_key: Some(ApiKey::new("fake_api_key").unwrap()),
        cluster: Cluster::MainnetBeta,
        endpoints: HeliusEndpoints {
            api: url.to_string(),
            rpc: url.to_string(),
        },
        custom_url: None,
    });

    let client: Client = Client::new();
    let rpc_client: Arc<RpcClient> = Arc::new(RpcClient::new(Arc::new(client.clone()), Arc::clone(&config)).unwrap());
    let helius: Helius = Helius {
        config,
        client,
        rpc_client,
        async_rpc_client: None,
        ws_client: None,
    };

    let response: Result<Identity> = helius.get_wallet_identity("UnknownAddress123").await;
    assert!(response.is_err(), "Expected an error for unknown wallet");
}

#[tokio::test]
async fn test_wallet_methods_reject_empty_or_invalid_wallet() {
    let server: Server = Server::new_with_opts_async(mockito::ServerOpts::default()).await;
    let url: String = format!("{}/", server.url());

    let config: Arc<Config> = Arc::new(Config {
        api_key: Some(ApiKey::new("fake_api_key").unwrap()),
        cluster: Cluster::MainnetBeta,
        endpoints: HeliusEndpoints {
            api: url.clone(),
            rpc: url,
        },
        custom_url: None,
    });

    let client: Client = Client::new();
    let rpc_client: Arc<RpcClient> = Arc::new(RpcClient::new(Arc::new(client.clone()), Arc::clone(&config)).unwrap());
    let helius: Helius = Helius {
        config,
        client,
        rpc_client,
        async_rpc_client: None,
        ws_client: None,
    };

    for invalid_wallet in [
        "",
        "   ",
        " HXsKP7wrBWaQ8T2Vtjry3Nj3oUgwYcqq9vrHDM12G664 ",
        "a\tb",
        ".",
        "..",
        ".sol",
        "toly.",
        "a..b",
        "%2e",
        "%2e%2e",
        "wallet%2Fslash",
        "wallet/with/slash",
        "wallet?query=1",
        "wallet#frag",
        "wallet\\backslash",
    ] {
        let identity_res = helius.get_wallet_identity(invalid_wallet).await;
        assert!(
            matches!(identity_res, Err(helius::error::HeliusError::InvalidInput(ref text)) if text.contains("wallet")),
            "Expected InvalidInput for get_wallet_identity({:?}), got: {:?}",
            invalid_wallet,
            identity_res
        );

        let balances_res = helius
            .get_wallet_balances(invalid_wallet, None, None, None, None, None)
            .await;
        assert!(
            matches!(balances_res, Err(helius::error::HeliusError::InvalidInput(ref text)) if text.contains("wallet")),
            "Expected InvalidInput for get_wallet_balances({:?}), got: {:?}",
            invalid_wallet,
            balances_res
        );

        let history_res = helius
            .get_wallet_history(invalid_wallet, None, None, None, None, None)
            .await;
        assert!(
            matches!(history_res, Err(helius::error::HeliusError::InvalidInput(ref text)) if text.contains("wallet")),
            "Expected InvalidInput for get_wallet_history({:?}), got: {:?}",
            invalid_wallet,
            history_res
        );

        let transfers_res = helius.get_wallet_transfers(invalid_wallet, None, None).await;
        assert!(
            matches!(transfers_res, Err(helius::error::HeliusError::InvalidInput(ref text)) if text.contains("wallet")),
            "Expected InvalidInput for get_wallet_transfers({:?}), got: {:?}",
            invalid_wallet,
            transfers_res
        );

        let funding_res = helius.get_wallet_funding_source(invalid_wallet).await;
        assert!(
            matches!(funding_res, Err(helius::error::HeliusError::InvalidInput(ref text)) if text.contains("wallet")),
            "Expected InvalidInput for get_wallet_funding_source({:?}), got: {:?}",
            invalid_wallet,
            funding_res
        );

        let balance_at_res = helius
            .get_wallet_balance_at(
                invalid_wallet,
                "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
                helius::types::BalanceAtQuery::Time(1736536800),
            )
            .await;
        assert!(
            matches!(balance_at_res, Err(helius::error::HeliusError::InvalidInput(ref text)) if text.contains("wallet")),
            "Expected InvalidInput for get_wallet_balance_at({:?}), got: {:?}",
            invalid_wallet,
            balance_at_res
        );
    }
}

#[tokio::test]
async fn test_get_wallet_identity_accepts_domain_name() {
    let mut server: Server = Server::new_with_opts_async(mockito::ServerOpts::default()).await;
    let url: String = format!("{}/", server.url());

    let mock_response: Identity = Identity {
        address: "86xCnPeV69n6t3DnyGvkKobf9FdN2H9oiVDdaMpo2MMY".to_string(),
        entity_type: "individual".to_string(),
        name: "Toly".to_string(),
        category: "Individual".to_string(),
        tags: vec!["SNS".to_string()],
    };

    let toly_mock = server
        .mock("GET", "/v1/wallet/toly.sol/identity?api-key=fake_api_key")
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(serde_json::to_string(&mock_response).unwrap())
        .create();

    // These Unicode fixtures exercise URL encoding. The live Wallet API currently
    // accepts only ASCII domains for identity lookups.
    let cafe_mock = server
        .mock("GET", "/v1/wallet/caf%C3%A9.sol/identity?api-key=fake_api_key")
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(serde_json::to_string(&mock_response).unwrap())
        .create();

    let pizza_mock = server
        .mock("GET", "/v1/wallet/%F0%9F%8D%95.sol/identity?api-key=fake_api_key")
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body(serde_json::to_string(&mock_response).unwrap())
        .create();

    let config: Arc<Config> = Arc::new(Config {
        api_key: Some(ApiKey::new("fake_api_key").unwrap()),
        cluster: Cluster::MainnetBeta,
        endpoints: HeliusEndpoints {
            api: url.to_string(),
            rpc: url.to_string(),
        },
        custom_url: None,
    });

    let client: Client = Client::new();
    let rpc_client: Arc<RpcClient> = Arc::new(RpcClient::new(Arc::new(client.clone()), Arc::clone(&config)).unwrap());
    let helius: Helius = Helius {
        config,
        client,
        rpc_client,
        async_rpc_client: None,
        ws_client: None,
    };

    for domain in ["toly.sol", "café.sol", "🍕.sol"] {
        let response: Result<Identity> = helius.get_wallet_identity(domain).await;
        assert!(
            response.is_ok(),
            "Expected domain wallet {domain:?} to succeed, got: {:?}",
            response.err()
        );
        assert_eq!(response.unwrap().name, "Toly");
    }

    toly_mock.assert();
    cafe_mock.assert();
    pizza_mock.assert();
}
