use super::helpers::mock_helius;

use helius::error::Result;
use helius::types::*;

use mockito::{self, Server};
use serde_json::{json, Value};

const OWNER: &str = "86xCnPeV69n6t3DnyGvkKobf9FdN2H9oiVDdaMpo2MMY";
const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const TOKEN_ACCOUNT: &str = "9xQeWvG816bUx9EPjHmaT23yvVM2ZWbrrpZb9PusVFin";

fn token_account() -> Value {
    json!({
        "pubkey": TOKEN_ACCOUNT,
        "account": {
            "lamports": 2039280,
            "owner": TOKEN_PROGRAM,
            "data": ["base64encodeddata", "base64"],
            "executable": false,
            "rentEpoch": 361,
            "space": 165
        }
    })
}

/// Calls `get_token_accounts_by_owner_v2` against a server that answers with `result`.
async fn fetch_page(result: Value) -> Result<GetTokenAccountsByOwnerV2Response> {
    let mut server: Server = Server::new_with_opts_async(mockito::ServerOpts::default()).await;
    server
        .mock("POST", "/?api-key=fake_api_key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(json!({ "jsonrpc": "2.0", "id": "1", "result": result }).to_string())
        .create();

    mock_helius(&server.url())
        .rpc()
        .get_token_accounts_by_owner_v2(
            OWNER.to_string(),
            TokenAccountsOwnerFilter::Program {
                program_id: TOKEN_PROGRAM.to_string(),
            },
            GetTokenAccountsByOwnerV2Config::default(),
        )
        .await
}

/// Without `withContext`, `value` is the array of accounts and `paginationKey` sits next to it.
#[tokio::test]
async fn test_get_token_accounts_by_owner_v2_success() {
    let response = fetch_page(json!({ "value": [token_account()], "paginationKey": "cursor-1" }))
        .await
        .expect("the default response shape should decode");

    assert!(response.context.is_none());
    assert_eq!(response.value.accounts.len(), 1);
    assert_eq!(response.value.accounts[0].pubkey, TOKEN_ACCOUNT);
    assert_eq!(response.value.accounts[0].account.lamports, 2039280);
    assert_eq!(response.value.count, 1);
    assert_eq!(response.pagination_key.as_deref(), Some("cursor-1"));
    assert_eq!(response.value.pagination_key.as_deref(), Some("cursor-1"));
}

#[tokio::test]
async fn test_get_token_accounts_by_owner_v2_empty() {
    let response = fetch_page(json!({ "value": [], "paginationKey": null }))
        .await
        .expect("an empty page should decode");

    assert!(response.value.accounts.is_empty());
    assert_eq!(response.value.count, 0);
    assert!(response.pagination_key.is_none());
    assert!(response.value.pagination_key.is_none());
}

/// With `withContext: true`, the accounts and `paginationKey` are both under `value`.
#[tokio::test]
async fn test_get_token_accounts_by_owner_v2_with_context() {
    let response = fetch_page(json!({
        "context": { "slot": 411895550, "apiVersion": "3.1.9" },
        "value": { "accounts": [token_account()], "paginationKey": "cursor-1" }
    }))
    .await
    .expect("the withContext response shape should decode");

    let context = response.context.as_ref().expect("context should be present");
    assert_eq!(context.slot, 411895550);
    assert_eq!(context.api_version.as_deref(), Some("3.1.9"));
    assert_eq!(response.value.accounts.len(), 1);
    assert_eq!(response.value.count, 1);
    assert_eq!(response.pagination_key.as_deref(), Some("cursor-1"));
    assert_eq!(response.value.pagination_key.as_deref(), Some("cursor-1"));

    // A serialized response can be read back
    let serialized = serde_json::to_value(&response).unwrap();
    let restored: GetTokenAccountsByOwnerV2Response = serde_json::from_value(serialized.clone()).unwrap();
    assert_eq!(serde_json::to_value(&restored).unwrap(), serialized);
}

#[tokio::test]
async fn test_get_token_accounts_by_owner_v2_rejects_malformed_accounts() {
    let response = fetch_page(json!({ "value": [{ "pubkey": TOKEN_ACCOUNT }], "paginationKey": null })).await;

    assert!(response.is_err(), "an account without `account` should not decode");
}
