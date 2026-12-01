# Helius SDK
An asynchronous Helius Rust SDK for building the future of Solana

## Documentation
The latest documentation can be found [here on docs.rs](https://docs.rs/helius/latest/helius/)

## Changelog
See [CHANGELOG.md](https://github.com/helius-labs/helius-rust-sdk/blob/dev/CHANGELOG.md) for the full release history.

## Contributions
Interested in contributing to the Helius Rust SDK? Read the following [contributions guide](https://github.com/helius-labs/helius-rust-sdk/blob/dev/CONTRIBUTIONS.md) before opening up a pull request!

## Installation
To start using the Helius Rust SDK in your project, add it as a dependency via `cargo`. Open your project's `Cargo.toml` and add the following line under `[dependencies]`:
```toml
helius = "5.0"
```
where `5.0` is the current major version (see [crates.io](https://crates.io/crates/helius) for the latest release). Alternatively, use `cargo add helius` to add the dependency directly via the command line. This will automatically find the latest version compatible with your project and add it to your `Cargo.toml`.

Remember to run `cargo update` regularly to fetch the latest version of the SDK.

### TLS Options
The Helius Rust SDK uses the native TLS implementation by default via:
```toml
[dependencies]
helius = "5.0"
```

However, the SDK also supports `rustls`. Add the following to your `Cargo.toml` to use `rustls` instead of the native TLS implementation:
```toml
[dependencies]
helius = { version = "5.0", default-features = false, features = ["rustls"] }
```

Using `rustls` may be preferred in environments where OpenSSL is not available or when a pure Rust TLS implementation is desired. However, it may not support all the same features as the native TLS implementation

## Usage
### Quick Start
The SDK provides a [`Helius`](https://github.com/helius-labs/helius-rust-sdk/blob/dev/src/client.rs) instance that can be configured with an API key and a given Solana cluster. Developers can generate a new API key on the [Helius Developer Dashboard](https://dev.helius.xyz/dashboard/app). This instance acts as the main entry point for interacting with the SDK by providing methods to access different Solana and RPC client functionalities.

There are three simple constructors and a builder for advanced configuration:

| Constructor | Use Case |
|---|---|
| `Helius::new(api_key, cluster)` | Basic RPC operations with Helius endpoints |
| `Helius::new_async(api_key, cluster)` | Full-featured: async Solana client + WebSocket + confirmed commitment |
| `Helius::new_with_url(url)` | Custom RPC endpoint (no API key required) |
| `HeliusBuilder::new()` | Advanced configuration (custom timeouts, TLS, etc.) |

### `Helius::new()` — Basic Client
The simplest way to get started. Creates a client for standard Helius RPC operations. This constructor is **synchronous**:
```rust
use helius::Helius;
use helius::error::Result;
use helius::types::{Cluster, GetAssetRequest, GetAssetResponseForAsset};

#[tokio::main]
async fn main() -> Result<()> {
    let helius = Helius::new("YOUR_API_KEY", Cluster::MainnetBeta)?;

    let request = GetAssetRequest {
        id: "F9Lw3ki3hJ7PF9HQXsBzoY8GyE6sPoEZZdXJBsTTD2rk".to_string(),
        display_options: None,
    };

    let response: Result<Option<GetAssetResponseForAsset>> = helius.rpc().get_asset(request).await;

    match response {
        Ok(Some(asset)) => println!("Asset: {:?}", asset),
        Ok(None) => println!("No asset found."),
        Err(e) => println!("Error retrieving asset: {:?}", e),
    }

    Ok(())
}
```

### `Helius::new_async()` — Full-Featured Client
The recommended constructor for production applications. Includes async Solana RPC, WebSocket streaming, and confirmed commitment level:
```rust
use helius::Helius;
use helius::types::Cluster;

#[tokio::main]
async fn main() {
    let helius = Helius::new_async("YOUR_API_KEY", Cluster::MainnetBeta)
        .await
        .expect("Failed to create client");

    // Async Solana RPC
    let async_client = helius.async_connection().expect("Async client available");

    // Enhanced WebSocket streaming
    let ws = helius.ws().expect("WebSocket available");
}
```

### `Helius::new_with_url()` — Custom RPC Endpoint
Use your own RPC node, a third-party provider, or localhost for development. No API key required. This constructor is **synchronous**:
```rust
use helius::Helius;

fn main() {
    // Custom RPC provider
    let helius = Helius::new_with_url("https://my-rpc-provider.com/")
        .expect("Failed to create client");

    // Local development
    let local = Helius::new_with_url("http://localhost:8899")
        .expect("Failed to create client");
}
```

### `HeliusBuilder` — Advanced Configuration
For fine-grained control over the client configuration, use the builder pattern:
```rust
use helius::HeliusBuilder;
use helius::types::Cluster;
use solana_commitment_config::CommitmentConfig;
use std::time::Duration;

#[tokio::main]
async fn main() {
    // Custom RPC with API key and specific commitment
    let helius = HeliusBuilder::new()
        .with_api_key("YOUR_API_KEY").unwrap()
        .with_cluster(Cluster::MainnetBeta)
        .with_async_solana()
        .with_commitment(CommitmentConfig::confirmed())
        .build()
        .await
        .expect("Failed to build client");

    // Custom URL with separate API and RPC endpoints
    let helius = HeliusBuilder::new()
        .with_custom_url("https://rpc.example.com/").unwrap()
        .with_custom_api_url("https://api.example.com/").unwrap()
        .with_api_key("optional-key").unwrap()
        .build()
        .await
        .expect("Failed to build client");

    // Custom HTTP client with timeouts
    let http_client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap();

    let helius = HeliusBuilder::new()
        .with_api_key("YOUR_API_KEY").unwrap()
        .with_cluster(Cluster::MainnetBeta)
        .with_http_client(http_client)
        .with_websocket(Some(5), Some(15)) // custom ping/pong timeouts
        .build()
        .await
        .expect("Failed to build client");

    // Send RPC rebates to a wallet (adds rebate-address=<wallet> to the RPC URL).
    // The address is validated, so replace the placeholder with your base58 wallet address first
    let helius = HeliusBuilder::new()
        .with_api_key("YOUR_API_KEY").unwrap()
        .with_cluster(Cluster::MainnetBeta)
        .with_rebate_address("YOUR_WALLET_ADDRESS").unwrap()
        .build()
        .await
        .expect("Failed to build client");
}
```

### `HeliusFactory`
The SDK also comes equipped with `HeliusFactory`, a factory for creating instances of `Helius`. This factory allows for a centralized configuration and creation of `Helius` clients so work can be done across multiple clusters at the same time. Using a factory simplifies client code and enhances maintainability by ensuring that all `Helius` clients are configured consistently. It has the following functionality:
- A [`new` method](https://github.com/helius-labs/helius-rust-sdk/blob/a79a751e1a064125010bdb359068a366d635d005/src/factory.rs#L21-L36) used to create a new `HeliusFactory` capable of producing `Helius` clients. Note this method does not create a `reqwest` client
- A [`with_client` method](https://github.com/helius-labs/helius-rust-sdk/blob/a79a751e1a064125010bdb359068a366d635d005/src/factory.rs#L38-L53) used to provide a given `HeliusFactory` created with the `new` method its own `reqwest` client
- A [`create` method](https://github.com/helius-labs/helius-rust-sdk/blob/a79a751e1a064125010bdb359068a366d635d005/src/factory.rs#L55-L94) used to create multiple `Helius` clients in a thread-safe manner

### Embedded Solana Client
The `Helius` client has an embedded [Solana client](https://docs.rs/solana-client/latest/solana_client/rpc_client/struct.RpcClient.html) that can be accessed via `helius.connection().request_name()` where `request_name()` is a given [RPC method](https://docs.rs/solana-client/latest/solana_client/rpc_client/struct.RpcClient.html#implementations). A full list of all Solana RPC HTTP methods can be found [here](https://solana.com/docs/rpc/http).

For asynchronous operations, use `Helius::new_async()` or `HeliusBuilder` with `.with_async_solana()`. The async client can be accessed via `helius.async_connection()?.some_async_method().await?` where `some_async_method()` is a given async RPC method.

### Enhanced WebSockets
Use `Helius::new_async()` or `HeliusBuilder` with `.with_websocket(None, None)` to create a client with WebSocket support. This enables our [Enhanced WebSocket methods](https://www.helius.dev/docs/enhanced-websockets) [`transactionSubscribe`](https://www.helius.dev/docs/enhanced-websockets/transaction-subscribe) and [`accountSubscribe`](https://www.helius.dev/docs/enhanced-websockets/account-subscribe)

### Pre Confirmations (`preconfSubscribe`)
Pre Confirmations are Helius's lowest-latency transaction stream: scheduled transactions are delivered over WebSocket **before** they are shredded. A pre-confirmation is an **early signal, not a guarantee** — a streamed transaction may still fail to land. Coverage is **not continuous**: it scales with the share of stake forwarding scheduled transactions to Helius, so expect gaps. Pricing is credit-based (10 credits per notification message), the same model as other Helius WebSocket subscriptions.

Served from the Gatekeeper endpoint (`wss://beta.helius-rpc.com`). Despite the `beta` host name this is not a beta product — it is where Pre Confirmations launch during the Gatekeeper migration.

Use the standalone [`PreconfClient`](src/preconf.rs):

```rust
use futures_util::StreamExt;
use helius::preconf::PreconfClient;

let (client, mut stream) = PreconfClient::connect_with_api_key("your_api_key").await?;
while let Some(event) = stream.next().await {
    // event: { version, slot, transaction_index, status, transaction, transaction_bytes }
    println!("v{} slot={} index={} status={:?}", event.version, event.slot, event.transaction_index, event.status);
}
client.shutdown().await?;
```

`preconfSubscribe` takes no filter parameters — it streams **all** scheduled transactions. Notifications are **binary** frames (the subscribe ack is a JSON text frame); the layout is little-endian `version:u8 | slot:u64_le | transaction_index:u64_le | status:u8 | transaction wire bytes`, where the transaction is legacy, v0, or v1 and is decoded with `wincode` (`bincode` cannot read v1). The leading `version` byte is checked first (currently `1`); unknown versions are dropped. `status` is exposed as the `PreconfStatus` enum (`Failed = 0`, `Success = 1`, `Unknown = 2`). Each notification exposes the decoded `VersionedTransaction` plus the raw `transaction_bytes`. See [`examples/websockets/preconf_subscribe.rs`](examples/websockets/preconf_subscribe.rs).

### Parsed Streams
[Parsed Streams](https://www.helius.dev/docs/parsed-streams) pushes decoded transactions in real time, filtered on the server by program, instruction name, account, or account role. It is the streaming counterpart to Parsed Events and the successor to enhanced transaction webhooks; notifications use the same transfer, summary, and decoded-instruction types as Parsed Events. Available on all plans at 1 credit per delivered event. Create a client with `helius.parsed_streams()?` (requires an API key; mainnet only) or the standalone `ParsedStreamsClient::new(api_key)`, with types in `helius::types::parsed_streams`.

```rust
use futures_util::StreamExt;
use helius::types::parsed_streams::ParsedTransactionFilter;

let streams = helius.parsed_streams()?;
let mut subscription = streams
    .parsed_transaction_subscribe(
        ParsedTransactionFilter {
            programs: Some(vec!["JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4".to_string()]),
            ..Default::default()
        },
        None,
    )
    .await?;

while let Some(notification) = subscription.next().await {
    let value = notification?.value;
    for &i in value.matched_indexes.as_deref().unwrap_or_default() {
        let instruction = &value.instructions[i];
        println!("{} {:?}", value.transaction.signature, instruction.instruction_name);
    }
}
```

- `parsed_transaction_subscribe(filter, options)` - Subscribes with a filter (`programs`, `instruction_names`, `accounts.include`, `accounts.roles`, `include_failed`, `include_cpi`). `options.details` is `Full` (the default: the whole transaction plus `matched_indexes`) or `Matched` (only the matching instructions). Returns a `Stream` of `Result<ParsedTransactionNotification>`; dropping it unsubscribes
- `raw_transaction_subscribe(filter)` - Same, with `raw` details: matching instructions as base58 data only
- `parsed_transaction_unsubscribe(subscription_id)` - Unsubscribes by current id
- `close()` - Closes the connection and ends every subscription

Delivery is **at most once**: the server doesn't replay what confirmed while a connection was down, and it closes connections routinely (10 minutes without a match, deploys, network edge recycling). The client reconnects with backoff and resubscribes every filter on its own; `ParsedStreamsOptions::with_on_reconnect` reports the close code and the last slot delivered so you can backfill the gap from RPC. A subscription ends with an error rather than silently dropping data when it can't be kept alive: a policy close from the server (code 1008, sent when the client falls more than 2048 notifications behind or the API key or plan changes; the error includes the server's reason), 10,000 unread notifications in the client, a filter rejected on resubscribe, or reconnect attempts exhausted. Client messages are paced to the server's 10-per-second limit, and each connection holds up to 25 subscriptions. The client pings every 30 seconds, since the server drops a connection the client hasn't written to for 5 minutes, and treats 60 seconds without a frame (pongs included) as a dead connection. See [`examples/parsed_streams/subscribe.rs`](examples/parsed_streams/subscribe.rs).

### Examples
More examples of how to use the SDK can be found in the [`examples`](https://github.com/helius-labs/helius-rust-sdk/tree/dev/examples) directory.

## Error Handling
### Common Error Codes
You may encounter several error codes when working with the Helius Rust SDK. Below is a table detailing some of the common error codes along with additional information to aid with troubleshooting:

| Error Code | Error Message             | More Information                                                                           |
|------------|---------------------------|---------------------------------------------------------------------------------------------|
| 401        | Unauthorized              | This occurs when an invalid API key is provided or access is restricted |
| 429        | Too Many Requests         | This indicates that the user has exceeded the request limit in a given timeframe or is out of credits |
| 5XX        | Internal Server Error     | This is a generic error message for server-side issues. Please contact Helius support for assistance |

If you encounter any of these errors:
- Refer to [`errors.rs`](https://github.com/helius-labs/helius-rust-sdk/blob/dev/src/error.rs) for a list of all possible errors returned by the `Helius` client
- Refer to the [Helius documentation](https://www.helius.dev/docs/) for further guidance
- Reach out to the Helius support team for more detailed assistance

### Result Type Alias
The SDK also has [a handy type alias for `Result`](https://github.com/helius-labs/helius-rust-sdk/blob/c24bdf3179998895e73fe455d38bd7faa2c50df5/src/error.rs#L147-L148) where `Result<(some type), HeliusError>` and be simplified to `Result<(some type)>`

## Methods
Our SDK is designed to provide a seamless developer experience when building on Solana. We've separated the core functionality into various segments:

### DAS API
- [`get_asset`](https://www.helius.dev/docs/api-reference/das/getasset) - Gets an asset by its ID
- [`get_asset_batch`](https://www.helius.dev/docs/api-reference/das/getassetbatch) - Gets multiple assets by their ID
- [`get_asset_proof`](https://www.helius.dev/docs/api-reference/das/getassetproof) - Gets a merkle proof for a compressed asset by its ID
- [`get_asset_proof_batch`](https://www.helius.dev/docs/api-reference/das/getassetproofbatch) - Gets multiple asset proofs by their IDs
- [`get_assets_by_owner`](https://www.helius.dev/docs/api-reference/das/getassetsbyowner) - Gets a list of assets owned by a given address
- [`get_assets_by_authority`](https://www.helius.dev/docs/api-reference/das/getassetsbyauthority) - Gets a list of assets of a given authority
- [`get_assets_by_creator`](https://www.helius.dev/docs/api-reference/das/getassetsbycreator) - Gets a list of assets of a given creator
- [`get_assets_by_group`](https://www.helius.dev/docs/api-reference/das/getassetsbygroup) - Gets a list of assets by a group key and value
- [`search_assets`](https://www.helius.dev/docs/api-reference/das/searchassets) - Gets assets based on the custom search criteria passed in
- [`get_signatures_for_asset`](https://www.helius.dev/docs/api-reference/das/getsignaturesforasset) - Gets transaction signatures for a given asset
- [`get_token_accounts`](https://www.helius.dev/docs/api-reference/das/gettokenaccounts) - Gets information about all token accounts for a specific mint or owner
- [`get_nft_edition`](https://www.helius.dev/docs/api-reference/das/getnfteditions) - Gets all the NFT editions  associated with a specific master NFT

### ZK Compression
- [`get_compressed_account`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedaccount) - Gets a compressed account by its address or hash
- [`get_compressed_account_proof`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedaccountproof) - Gets a Merkle proof for a compressed account
- [`get_compressed_accounts_by_owner`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedaccountsbyowner) - Gets all compressed accounts owned by a given address
- [`get_compressed_balance`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedbalance) - Gets the balance of a compressed account
- [`get_compressed_balance_by_owner`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedbalancebyowner) - Gets the total compressed SOL balance across all accounts owned by a given address
- [`get_compressed_mint_token_holders`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedminttokenholders) - Lists all holders of a specific compressed token mint
- [`get_compressed_token_account_balance`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedtokenaccountbalance) - Gets the token balance of a compressed token account
- [`get_compressed_token_accounts_by_delegate`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedtokenaccountsbydelegate) - Gets all compressed token accounts delegated to a specific address
- [`get_compressed_token_accounts_by_owner`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedtokenaccountsbyowner) - Gets all compressed token accounts owned by a specific address
- [`get_compressed_token_balances_by_owner`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedtokenbalancesbyowner) - Gets all token balances for compressed accounts owned by an address
- [`get_compressed_token_balances_by_owner_v2`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressedtokenbalancesbyownerv2) - Enhanced version of `get_compressed_token_balances_by_owner` with additional iteration support
- [`get_compression_signatures_for_account`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressionsignaturesforaccount) - Gets transaction signatures associated with a compressed account
- [`get_compression_signatures_for_owner`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressionsignaturesforowner) - Gets transaction signatures for all compressed accounts owned by an address
- [`get_compression_signatures_for_token_owner`](https://www.helius.dev/docs/api-reference/zk-compression/getcompressionsignaturesfortokenowner) - Gets transaction signatures for compressed token accounts owned by an address
- [`get_indexer_health`](https://www.helius.dev/docs/api-reference/zk-compression/getindexerhealth) - Returns the health status of the compression indexer
- [`get_indexer_slot`](https://www.helius.dev/docs/api-reference/zk-compression/getindexerslot) - Gets the latest slot processed by the compression indexer
- [`get_latest_compression_signatures`](https://www.helius.dev/docs/api-reference/zk-compression/getlatestcompressionsignatures) - Gets the most recent compression transaction signatures across the network
- [`get_latest_non_voting_signatures`](https://www.helius.dev/docs/api-reference/zk-compression/getlatestnonvotingsignatures) - Gets the most recent non-voting transaction signatures
- [`get_multiple_compressed_account_proofs`](https://www.helius.dev/docs/api-reference/zk-compression/getmultiplecompressedaccountproofs) - Gets Merkle proofs for multiple compressed accounts in a single request
- [`get_multiple_compressed_accounts`](https://www.helius.dev/docs/api-reference/zk-compression/getmultiplecompressedaccounts) - Gets multiple compressed accounts in a single request
- [`get_multiple_new_address_proofs`](https://www.helius.dev/docs/api-reference/zk-compression/getmultiplenewaddressproofs) - Gets proofs for multiple new addresses
- [`get_multiple_new_address_proofs_v2`](https://www.helius.dev/docs/api-reference/zk-compression/getmultiplenewaddressProofsv2) - Enhanced version of `get_multiple_new_address_proofs` with additional capabilities
- [`get_transaction_with_compression_info`](https://www.helius.dev/docs/api-reference/zk-compression/gettransactionwithcompressioninfo) - Gets transaction details including compression-specific metadata
- [`get_validity_proof`](https://www.helius.dev/docs/api-reference/zk-compression/getvalidityproof) - Gets a validity proof for compressed data

### Parsed Events API
[Parsed Events](https://www.helius.dev/docs/parsed-events) decodes transactions into instructions, transfers, and summaries using Helius's IDL catalog. It is the successor to the Enhanced Transactions API. Mainnet only (with a custom RPC URL, set `.with_cluster(Cluster::MainnetBeta)`); requires an API key; 10 credits per request, plus 1 per history page scanned for `scan`. Available on `helius.parsed_events()`, with types in `helius::types::parsed_events`.
- [`parse_transactions`](https://www.helius.dev/docs/api-reference/parsed-events/transactions) - Parses up to 100 transaction signatures. Each result carries a `parser_status`, so a missing transaction comes back as an item-level `parser_error` instead of failing the request
- [`get_transaction_history`](https://www.helius.dev/docs/api-reference/parsed-events/transaction-history) - Returns parsed transaction history for an address with slot and block-time bounds, paginated with `pagination_token`
- [`scan`](https://www.helius.dev/docs/api-reference/parsed-events/scan) - Searches an address's history server-side for transactions that call up to 20 programs' instructions (by IDL name and/or discriminator) or touch token mints (or native SOL, via `NATIVE_SOL_MINT`), and returns only the parsed matches. Each program and mint takes a `scope`: `Address` (the default) counts only instructions and balances involving the scanned address, `Transaction` counts any in the transaction. Each request scans up to 10,000 transactions and reports why it stopped in `scan.stopped_on`; keep calling with `pagination_token` while one is returned, even when `data` is empty
- `scan_signatures` / `scan_count` - The same scan, returning only each match's signature, slot, and block time, or only the number of matches
- `parse_transactions_raw` / `get_transaction_history_raw` / `scan_raw` - Same requests, with the response body returned as `Bytes` for decoding off the async runtime

Every request takes `raw_transaction` (`RawTransactionEncoding::Json`, `JsonParsed`, or `Base64`) to also return each original transaction, and history and scan take `token_accounts` (`TokenAccountsFilter::BalanceChanged` or `All`) to include transactions that touch only the address's token accounts.

See `examples/parsed_events/`.

### Enhanced Transactions API (Deprecated)
> **Deprecated:** the Enhanced Transactions API is in maintenance mode. Use `helius.parsed_events()` for new mainnet code; see the [migration guide](https://www.helius.dev/docs/parsed-events/guides/migrate-from-enhanced-transactions).
> `parse_transactions` maps to `parsed_events().parse_transactions` and `parsed_transaction_history` to `parsed_events().get_transaction_history`, with these differences:
> - `commitment` defaults to `confirmed` (was `finalized`); pass `ParsedEventsCommitment::Finalized` to keep the old behavior.
> - `limit` defaults to 100 (was 10).
> - History requires a wallet address; program-wide scans and the `source` / `transaction_type` filters are not supported (filter client-side on `parsed.summary`).
> - Results are wrapped: `{ signature, parser_status, parsed, parser_error }`, and history pages are `{ data, pagination_token }`.
> - Parsed Events is mainnet only, so devnet code should stay on the enhanced methods for now.

- [`parse_transactions`](https://www.helius.dev/docs/api-reference/enhanced-transactions/gettransactions) - Parses transactions given an array of transaction IDs
- [`parsed_transaction_history`](https://www.helius.dev/docs/api-reference/enhanced-transactions/gettransactionsbyaddress) - Retrieves a parsed transaction history for a specific address
- `parse_transactions_raw` / `parsed_transaction_history_raw` - Same requests, but the response body is returned as `Bytes` for decoding elsewhere (e.g. on tokio's blocking pool with `helius::request_handler::decode_response`), so a large page never parks an async worker. See `examples/enhanced/get_parsed_transaction_history_raw.rs`

### Webhooks
- [`append_addresses_to_webhook`](https://github.com/helius-labs/helius-rust-sdk/blob/2d161e1ebf6d06df686d9e248ea80de215457b40/src/webhook.rs#L50-L73) - Appends a set of addresses to a given webhook
- [`create_webhook`](https://www.helius.dev/docs/api-reference/webhooks/create-webhook) - Creates a webhook given account addresses
- [`delete_webhook`](https://www.helius.dev/docs/api-reference/webhooks/delete-webhook) - Deletes a given Helius webhook programmatically
- [`edit_webhook`](https://www.helius.dev/docs/api-reference/webhooks/update-webhook) - Edits a Helius webhook programmatically
- [`get_all_webhooks`](https://www.helius.dev/docs/api-reference/webhooks/get-all-webhooks) - Retrieves all Helius webhooks programmatically
- [`get_webhook_by_id`](https://www.helius.dev/docs/api-reference/webhooks/get-webhook) - Gets a webhook config given a webhook ID
- [`remove_addresses_from_webhook`](https://github.com/helius-labs/helius-rust-sdk/blob/bf24259e3333ae93126bb65b342c2c63e80e07a6/src/webhook.rs#L75-L105) - Removes a list of addresses from an existing webhook by its ID
- [`toggle_webhook`](https://www.helius.dev/docs/api-reference/webhooks/toggle-webhook) - Toggles a webhook on or off without deleting it

### Wallet API
- [`get_wallet_identity`](https://www.helius.dev/docs/api-reference/wallet-api/identity) - Gets identity information (name, type, category) for a known wallet address
- [`get_batch_wallet_identity`](https://www.helius.dev/docs/api-reference/wallet-api/identity) - Gets identity information for multiple wallet addresses in a single request (up to 100)
- [`get_wallet_balances`](https://www.helius.dev/docs/api-reference/wallet-api/balances) - Gets token and NFT balances for a wallet, sorted by USD value
- [`get_wallet_balance_at`](https://www.helius.dev/docs/api-reference/wallet-api/balance-at) - Gets a wallet's balance of a specific token or native SOL at a past timestamp, datetime, or slot
- [`get_wallet_history`](https://www.helius.dev/docs/api-reference/wallet-api/history) - Gets parsed transaction history with balance changes for a wallet
- [`get_wallet_transfers`](https://www.helius.dev/docs/api-reference/wallet-api/transfers) - Gets all token transfer activity for a wallet
- [`get_wallet_funding_source`](https://www.helius.dev/docs/api-reference/wallet-api/funded-by) - Discovers the original funding source of a wallet

### Admin API
- `get_project_usage` - Gets billing-period credits, prepaid credits, subscription details, and per-product usage breakdown for a project

Admin API access is feature-gated per project and served from `https://admin-api.helius.xyz/v0`. The API key must belong to the same project as the requested `project_id`.

### Helius Sender
- [`create_smart_transaction_with_tip_for_sender`](https://github.com/helius-labs/helius-rust-sdk/blob/47d68afcf644938bc474f609368b214170423bba/src/optimized_transaction.rs#L978-L1007) - Creates an optimized smart transaction with an appended tip transfer instruction for Sender
- [`determine_tip_lamports`](https://github.com/helius-labs/helius-rust-sdk/blob/47d68afcf644938bc474f609368b214170423bba/src/optimized_transaction.rs#L966-L976) - Determines the tip amount in lamports from the 75th-percentile tip floor, clamped between the tier minimum required by Sender and a ceiling (`DEFAULT_MAX_TIP_LAMPORTS`, or `SenderSendOptions::max_tip_lamports`)
- [`fetch_tip_floor_75th`](https://github.com/helius-labs/helius-rust-sdk/blob/47d68afcf644938bc474f609368b214170423bba/src/optimized_transaction.rs#L940-L964) - Fetches the 75th percentile landed tip floor from Jito's endpoint (in SOL)
- [`send_and_confirm_via_sender`](https://github.com/helius-labs/helius-rust-sdk/blob/47d68afcf644938bc474f609368b214170423bba/src/optimized_transaction.rs#L1023-L1071) - Send a signed tx via Sender `/fast` and poll until confirmed (or until timeout/last valid blockhash expiry)
- [`send_smart_transaction_with_sender`](https://github.com/helius-labs/helius-rust-sdk/blob/dev/src/optimized_transaction.rs) - Builds an optimized tx and sends it via Sender
- [`send_bundle_with_sender`](https://github.com/helius-labs/helius-rust-sdk/blob/dev/src/optimized_transaction.rs) - Submits a bundle of up to 5 transactions to Sender Max via `sendBundle`. The caller includes only the 0.001 SOL Sender tip in ≥1 transaction; Helius adds any pathway tips. Landing is tracked per-transaction by signature (not bundle IDs)

Sender is mainnet only and needs the client's API key. It sends to `https://mainnet.helius-rpc.com/fast` (`?swqos_only=true` for SWQOS-only); on a devnet client, or one without a key, the Sender methods return `HeliusError::InvalidInput` before building or sending anything.

**[MEV Protect](https://www.helius.dev/docs/sending-transactions/mev-protect)** routes transactions away from validators statistically linked to sandwich attacks. It's off by default. Turn it on for a whole client with `HeliusBuilder::with_mev_protect(true)` (or `Config::with_mev_protect(true)`): every send through that client is protected, including `send_transaction`, `send_smart_transaction`, and the Sender helpers. Or set it per call on the Sender helpers, which overrides the client setting:

```rust
let helius = HeliusBuilder::new()
    .with_api_key("YOUR_API_KEY")?
    .with_cluster(Cluster::MainnetBeta)
    .with_mev_protect(true)
    .build()
    .await?;

// Per-call override for send_smart_transaction_with_sender, send_and_confirm_via_sender, send_bundle_with_sender
let opts = SenderSendOptions::new().with_mev_protect(true);
```

Only a small fraction of stake is excluded, so the effect on landing rate is small; for the most latency-sensitive flows, measure with and without it first.

### Transaction v1 (Larger Transactions)

Agave 4.2 introduces **Transaction v1** (SIMD-0385), which raises the maximum transaction size from ~1,232 bytes to **4,096 bytes** (SIMD-0296). Opt in per transaction by setting `version: TransactionVersion::V1` on `CreateSmartTransactionConfig` (or `.with_v1()` on the seed config):

```rust
use helius::types::{CreateSmartTransactionConfig, TransactionVersion};

let config = CreateSmartTransactionConfig {
    instructions,
    signers,
    version: TransactionVersion::V1,
    ..Default::default()
};
let (tx, _last_valid_block_height) = helius.create_smart_transaction(&config).await?;
```

v1 differs from legacy/v0: the compute-unit limit and **total** priority fee (in lamports) live in the message header config instead of `ComputeBudget` instructions, and address lookup tables are not supported (providing `lookup_tables` with `V1` is rejected). v1 works across `create_smart_transaction`, `create_smart_transaction_with_seeds`, `send_smart_transaction`, and the Helius Sender path. Requires the Agave 4.2 (`solana-*` 4.x) release. See `examples/transactions/create_smart_transaction_v1.rs`.

> **Not yet active:** Transaction v1 is not activated on any cluster as of this release. Until the SIMD-0296/0385 feature gate activates, `simulateTransaction` returns `UnsupportedVersion`, so building or sending a v1 smart transaction returns an error.

### Smart Transactions
- [`create_smart_transaction`](https://github.com/helius-labs/helius-rust-sdk/blob/bd9e0b10c81ab9ea56dfcd286336b086f6737b64/src/optimized_transaction.rs#L131-L331) - Creates an optimized transaction based on the provided configuration 
- [`create_smart_transaction_with_seeds`](https://github.com/helius-labs/helius-rust-sdk/blob/8102d87c6551c7645389a813e60a832a2eaf98c7/src/optimized_transaction.rs#L478-L633) - Creates a thread-safe, optimized transaction using seed bytes
- [`create_smart_transaction_without_signers`](https://github.com/helius-labs/helius-rust-sdk/blob/47d68afcf644938bc474f609368b214170423bba/src/optimized_transaction.rs#L809-L938) - Creates an optimized transaction without requiring any signers
- [`get_compute_units`](https://github.com/helius-labs/helius-rust-sdk/blob/bd9e0b10c81ab9ea56dfcd286336b086f6737b64/src/optimized_transaction.rs#L34-L87) - Simulates a transaction to get the total compute units consumed
- [`get_compute_units_thread_safe`](https://github.com/helius-labs/helius-rust-sdk/blob/8102d87c6551c7645389a813e60a832a2eaf98c7/src/optimized_transaction.rs#L421-L476) - A thread-safe version of `get_compute_units`
- [`poll_transaction_confirmation`](https://github.com/helius-labs/helius-rust-sdk/blob/bd9e0b10c81ab9ea56dfcd286336b086f6737b64/src/optimized_transaction.rs#L89-L129) - Polls a transaction to check whether it has been confirmed in 5 second intervals with a 15 second timeout
- [`send_smart_transaction`](https://github.com/helius-labs/helius-rust-sdk/blob/bd9e0b10c81ab9ea56dfcd286336b086f6737b64/src/optimized_transaction.rs#L333-L364) - Builds and sends an optimized transaction, and handles its confirmation status
- [`send_and_confirm_transaction`](https://github.com/helius-labs/helius-rust-sdk/blob/bd9e0b10c81ab9ea56dfcd286336b086f6737b64/src/optimized_transaction.rs#L366-L412) - Sends a transaction and handles its confirmation status with retry logic
- [`send_smart_transaction_with_seeds`](https://github.com/helius-labs/helius-rust-sdk/blob/bd9e0b10c81ab9ea56dfcd286336b086f6737b64/src/optimized_transaction.rs#L414-L487) - Sends a smart transaction using seed bytes. This function is thread-safe

### RPC Methods
- [`get_priority_fee_estimate`](https://www.helius.dev/docs/api-reference/priority-fee/getpriorityfeeestimate#getpriorityfeeestimate) - Gets an estimate of the priority fees required for a transaction to be processed more quickly
- [`get_transactions_for_address`](https://www.helius.dev/docs/api-reference/rpc/http/gettransactionsforaddress) - Gets transaction history for a specific address with advanced filtering, sorting, and pagination. Optionally include transactions from associated token accounts
- `rpc().post_rpc_request_raw` - Sends any DAS / RPC V2 method and returns the JSON-RPC envelope as `Bytes` instead of decoding it, for callers who want to run deserialization of large pages (`getProgramAccountsV2`, `getAssetsByOwner`) on tokio's blocking pool. Pair with `helius::rpc_client::decode_rpc_response`, which unwraps `result` and surfaces a JSON-RPC `error` exactly as the typed methods do
- [`get_transfers_by_address`](https://www.helius.dev/docs/api-reference/rpc/http/gettransfersbyaddress) - Gets token and native SOL transfers for a specific address with counterparty, mint, direction, amount, slot, block time, sorting, and cursor pagination filters. Set `top_level_instruction: Some(true)` to return only transfers made by top-level instructions and leave out those made through CPIs, such as the SOL legs of a swap
- [`get_historical_account_info`](https://www.helius.dev/docs/api-reference/rpc/http/gethistoricalaccountinfo) - (Beta) Gets an account as it was at a past slot, or immediately after a specific transaction within that slot. Each account includes `last_updated_at`, the write that produced it
- [`get_historical_token_accounts_by_owner`](https://www.helius.dev/docs/api-reference/rpc/http/gethistoricaltokenaccountsbyowner) - (Beta) Gets a page of the SPL Token and Token-2022 accounts a wallet owned at a past slot or transaction, optionally for one mint or token program. `get_all_historical_token_accounts_by_owner` auto-paginates

### Helper Methods
- [`deserialize_str_to_number`](https://github.com/helius-labs/helius-rust-sdk/blob/dev/src/utils/deserialize_str_to_number.rs) - Deserializes a `String` to a `Number`
- [`is_valid_solana_address`](https://github.com/helius-labs/helius-rust-sdk/blob/dev/src/utils/is_valid_solana_address.rs) - Returns whether a given string slice is a valid Solana address
- [`make_keypairs`](https://github.com/helius-labs/helius-rust-sdk/blob/dev/src/utils/make_keypairs.rs) - Generates a specified number of keypairs

## Migrating Between Major Versions
Upgrading across a major version? See the [Migration Guide](MIGRATION.md) for the breaking changes in each release (2.x → 3.0, 1.x → 2.0, and 0.x → 1.0) and how to update your code.
