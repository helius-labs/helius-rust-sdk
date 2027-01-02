# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Migrating from 5.x
- **Import transaction and message types from `solana-transaction` 6 and `solana-message` 6,** not from `solana_sdk::transaction` or `solana_sdk::message`. This covers `Transaction`, `VersionedTransaction`, `VersionedMessage`, `v0::Message`, and `AddressLookupTableAccount`. Take `TransactionError` from `solana-transaction-error` 4. Types from the old paths no longer match the SDK's and fail to compile with "expected `VersionedTransaction`, found a different `VersionedTransaction`". See [`MIGRATION.md`](MIGRATION.md#5x--unreleased).
- **Use Rust 1.99.1 or newer.**
- **Stop reading `Webhook::auth_header`.** The field is gone, so keep your own copy of the secret. See [`MIGRATION.md`](MIGRATION.md#webhook-auth-header).

### Changed
- **Breaking: the SDK moves to the Agave 4.5.0 crates.** `solana-client`, `solana-rpc-client-api`, `solana-account-decoder`, and `solana-transaction-status-client-types` are pinned to `=4.5.0`, with `solana-sdk` 5.0.0, `solana-stake-interface` 5.1.1, and `wincode` 0.6.3. Agave 4.5 uses `solana-transaction` 6.0.0, `solana-message` 6.0.0, and `solana-transaction-error` 4.1.0, while `solana-sdk` 5.0.0 still re-exports older versions of them, so the SDK's public transaction and message types now come from those crates directly. The minimum Rust version is now 1.99.1, as Agave 4.5 requires.
- **Breaking: `Webhook` no longer has `auth_header`.** The header is a secret, and API responses never include it. You can still set it with `CreateWebhookRequest`, `CreateCollectionWebhookRequest` and `EditWebhookRequest`. `append_addresses_to_webhook` and `remove_addresses_from_webhook` keep the saved header.

### Fixed
- **`get_all_webhooks` no longer fails.** The API leaves `accountAddresses` out of the list, so the call failed with ``missing field `accountAddresses` `` for any project with a webhook. `Webhook::account_addresses` is now empty there. Use `get_webhook_by_id` to read the addresses.
- **Unsigned transactions can be simulated.** `create_smart_transaction_without_signers` simulated a v0 draft with no signatures. So did `get_compute_units` and `get_compute_units_thread_safe` without signers for `TransactionVersion::Auto`. Nodes can't decode such a draft, so those calls always failed with `failed to deserialize transaction`. The draft now carries a placeholder for each required signature. So does the versioned transaction that `create_smart_transaction_without_signers` returns, so `VersionedTransaction::try_partial_sign` can sign it.
- **Smart transactions can request a larger heap.** `create_smart_transaction` and `create_smart_transaction_without_signers` refused `ComputeBudgetInstruction::request_heap_frame` with "Cannot provide instructions that set the compute unit price and/or limit", although the SDK never sets a heap frame itself. On `TransactionVersion::V1`, `create_smart_transaction_with_seeds` and `build_v1_transaction` kept it as an instruction, which v1 ignores, so the program ran with the default 32 KiB heap. The instruction is now accepted, and on v1 its size moves to the message header config, for the compute unit simulation too. More than one is refused, as the runtime does.

## [5.0.0] - 2026-12-01

A major version because Sender moves to the mainnet gateway and three other changes alter public types or error variants. See [`MIGRATION.md`](MIGRATION.md#4x--50) for before-and-after code.

### Migrating from 4.x
- **Sender:** remove `with_region(...)` and any `warm_sender_connection` loop. Sender clients need an API key and a mainnet cluster; a `Helius::new_with_url` client can't use Sender, so build it with `HeliusBuilder` and `.with_cluster(Cluster::MainnetBeta)`.
- **`send_bundle_with_sender` errors:** match on the status variants (`RateLimitExceeded`, `Unauthorized`, …) and `Network` instead of `InvalidInput`.
- **`get_batch_wallet_identity`** returns `Vec<BatchIdentityResult>`. Match on `Resolved` / `Unresolved`, or check `is_unresolved()`.
- **`GetTransfersByAddressConfig`** has a new `top_level_instruction` field. Struct literals that list every field must add it; literals ending in `..Default::default()` compile unchanged.

### Added
- **`getTransfersByAddress` can leave out transfers made through CPIs.** `GetTransfersByAddressConfig::top_level_instruction` (`Option<bool>`, sent as `topLevelInstruction`) returns only transfers made by a transaction's top-level instructions when `Some(true)`. Transfers that programs make through CPIs (inner instructions), such as the SOL legs of a swap, are left out. Unset, the key is omitted and the server default (`false`) applies. `GetTransfersByAddressTransfer::inner_instruction_idx` is now documented: `0` means a top-level transfer, `1` or more a transfer made through a CPI. `examples/helius/get_transfers_by_address.rs` shows the option. **Breaking change (minor in scope):** code constructing `GetTransfersByAddressConfig` with a struct literal that enumerates every field must add the new one; literals ending in `..Default::default()` are unaffected.

### Changed
- **Breaking: Sender sends to the mainnet gateway, with the API key.** Customers no longer use regional Sender endpoints, and the regional hosts are closed to new users. Sender Max and SWQOS-only both send to `https://mainnet.helius-rpc.com/fast` (SWQOS-only adds `swqos_only=true`), with the client's API key as the `api-key` query parameter. Removed: `SenderSendOptions::region` and `with_region`, `SENDER_ENDPOINTS`, `SENDER_REGION_ALIASES`, `sender_ping_url` and `warm_sender_connection` (the gateway has no `/ping` route). `sender_fast_url` now takes `(&ApiKey, swqos_only, mev_protect)` and returns a `Url`; `SENDER_FAST_URL` is the base URL. The `phf` dependency is gone. See `MIGRATION.md`.
- **Breaking: the Sender methods check the client first.** `send_smart_transaction_with_sender`, `send_and_confirm_via_sender` and `send_bundle_with_sender` return `HeliusError::InvalidInput` on a devnet client ("Sender is only available on mainnet") or one without an API key ("API key is required for Sender"), before fetching the tip floor, building, signing or sending anything. A custom URL defaults to devnet, so set `.with_cluster(Cluster::MainnetBeta)` for a mainnet one. A client without a configured key uses the `api-key` on its custom RPC URL, if there is one. `Helius::new_with_url` clients always count as devnet; build mainnet custom-URL clients with `HeliusBuilder`.
- **Breaking: an unresolved domain no longer fails the whole batch identity lookup.** `get_batch_wallet_identity` now returns `Vec<BatchIdentityResult>`, in request order. `Resolved` holds a `ResolvedBatchIdentity` (the `Identity` plus the optional `inputDomain`). `Unresolved` holds an `UnresolvedBatchIdentity` with the domain that could not be resolved. Before, one unresolved domain made the whole response fail to deserialize. See `MIGRATION.md`. (#258)

### Fixed
- **Sender transport errors no longer carry the request URL.** Now that the Sender URL holds the API key, `reqwest` errors from Sender (refused connections, timeouts, unreadable responses) drop the URL before they become a `HeliusError`, so the key never reaches an error message or log.
- **Breaking: `send_bundle_with_sender` errors are classified by status.** An HTTP error is now `RateLimitExceeded` (429), `Unauthorized` (401/403), `BadRequest`, and so on, and a transport failure is `Network`, like the other Sender methods. Before, every failure was `InvalidInput`. Every project starts at 0 `sendBundle` requests per second, so `RateLimitExceeded` is the usual answer until its Sender tips unlock bundles.
- **Sender sends reuse connections.** The Sender methods send on the client's shared HTTP client instead of a new one per call, so repeated sends to the gateway skip the TCP and TLS handshake. A client set with `HeliusBuilder::with_http_client` now also applies to Sender.
- **A transaction that already landed returns as soon as a resend reports it.** When a resend from `send_and_confirm_transaction` (and so `send_smart_transaction`) fails preflight with `AlreadyProcessed`, the SDK now reads the signature status right away. It returns the signature if the transaction is confirmed, or its error if it failed on-chain. Before, it kept resending every 500 ms until the blockhash expired or the timeout (60 s by default) passed, and only then read the status. (#250)

## [4.0.0] - 2026-11-13

A major version because two fixes change public types (#245, #249). Most code upgrades without changes; see [Migrating from 3.x](#migrating-from-3x).

### Migrating from 3.x
- `CompressedProof::a`, `b`, and `c` are now `Vec<u8>` instead of `String`, matching the byte arrays `getValidityProof` returns. The old types failed to decode every real response, so only code that builds these structs or formats the fields needs a change (for example, `{}` to `{:?}`).
- `CompressedAccount::seq` is now `Option<u64>`. It's `None` for accounts in V2 (batched) state trees.
- `Interface` has two new variants, `MplCoreGroup` and `MplBubblegumV2`. Add arms for them, or a wildcard arm, to any exhaustive `match`.

### Added
- **Historical account state (beta).** Wrappers for the Helius-only [`getHistoricalAccountInfo`](https://www.helius.dev/docs/api-reference/rpc/http/gethistoricalaccountinfo) and [`getHistoricalTokenAccountsByOwner`](https://www.helius.dev/docs/api-reference/rpc/http/gethistoricaltokenaccountsbyowner) RPC methods. They read accounts as they were at a past slot, or immediately after a specific transaction within a slot. Mainnet only; Business plans and above; 0 credits per call.
  - `RpcClient::get_historical_account_info(address, query, config)` returns a `GetHistoricalAccountInfoResponse` whose `value` is the `HistoricalAccount`, or `None` if the account didn't exist at that position.
  - `RpcClient::get_historical_token_accounts_by_owner(owner, query, config)` returns one page of `HistoricalKeyedAccount`s with a `pagination_key`. `get_all_historical_token_accounts_by_owner` follows the cursor until it's `None`, including through short or empty pages that still carry one, and honors `max_pages` like the other auto-paginating helpers.
  - `HistoricalAccountQuery` selects the position: `latest()`, `at_slot(s)`, `after_transaction(s, i)`, `before_transaction(s, i)`, and `before(&last_updated_at)`, which steps to the state before a write so you can walk an account's history newest first.
  - Every `HistoricalAccount` carries `last_updated_at: AccountWritePosition` (`slot`, `transaction_index`), the write that produced the returned state. `HISTORICAL_ACCOUNT_COVERAGE_START_SLOT` (444,959,999) is where history begins; earlier slots return JSON-RPC error `-32018` as `HeliusError::RpcError`.
  - `GetHistoricalTokenAccountsByOwnerConfig::filter` takes an optional `TokenAccountsOwnerFilter`, flattened into the config object as `mint` or `programId`.
  - `GetHistoricalTokenAccountsByOwnerConfig::limit` accepts 1 to `HISTORICAL_TOKEN_ACCOUNTS_MAX_LIMIT` (25,000), which is also the server default. Other values return `HeliusError::InvalidInput` without sending a request.
  - `RpcContext` now derives `Default`.
  - `examples/helius/get_historical_account_state.rs` reads state before and after a transaction, walks back through an account's history, and lists a wallet's token accounts at a slot.

### Changed
- `get_all_program_accounts`, `get_all_token_accounts_by_owner`, and `get_all_historical_token_accounts_by_owner` share one pagination loop. Behavior is unchanged, except that `get_all_program_accounts` now logs per-page progress at `debug` instead of `info`.

### Fixed
- **A transaction that confirms late is no longer reported as expired.** `send_and_confirm_transaction` (and so `send_smart_transaction`) and the Sender confirmation path (`send_smart_transaction_with_sender`, `send_and_confirm_via_sender`) now read the signature status once more before returning a blockhash-expiry or timeout error. Before, a transaction that confirmed between the last poll and the expiry check was reported as failed, and a caller that rebuilt and resent it executed it twice. (#251)
- **Smart transactions on a `confirmed` client no longer fail with `BlockhashNotFound`.** `get_compute_units` simulated at `finalized` with a blockhash fetched at the client's commitment, so `create_smart_transaction` and `send_smart_transaction` failed on clients built with `Helius::new_async` or `with_commitment(confirmed)`. Simulation now uses the client's commitment, and `send_and_confirm_transaction` defaults an unset `preflight_commitment` to `confirmed`, matching the blockhash the smart transaction builders fetch. (#247)
- **ZK compression responses decode.** `getValidityProof` returns proof components as byte arrays, which the `String` fields never decoded. Accounts in V2 state trees come back with `"seq": null`, which failed the whole response of `getCompressedAccount`, `getMultipleCompressedAccounts`, the `...ByOwner` and token account methods, and `getTransactionWithCompressionInfo`. Breaking; see [Migrating from 3.x](#migrating-from-3x). (#249)
- **DAS pages with legacy NFTs, Core groups, or Bubblegum V2 assets decode.** `Interface::LegacyNFT` now matches the API's `"LEGACY_NFT"` instead of `"Legacy_NFT"`, and the new `MplCoreGroup` and `MplBubblegumV2` variants cover the other two interfaces. Before, one such asset failed the whole response. Breaking; see [Migrating from 3.x](#migrating-from-3x). (#245)
- DAS `Supply` fields (`print_max_supply`, `print_current_supply`, `edition_nonce`, `edition_number`) read the snake_case keys the API returns. They were always `None` before. (#246)
- `get_withdrawable_amount` returns the full balance (minus rent, if requested) for a stake account that's initialized but never delegated, instead of an error, as the TS SDK does. (#248)
- Admin and webhook methods that take a `project_id` or `webhook_id` reject an empty ID, or one with characters other than ASCII letters, digits, `-`, and `_`, with `HeliusError::InvalidInput`. Before, the ID went into the URL path as-is, so a value containing `../` or `?` could change which endpoint was called. (#242)

## [3.1.0] - 2026-10-28

### Added
- **Raw response access, so JSON decoding can run off the async runtime.** Every SDK method deserializes its response on the task that awaited it. For large payloads — a full page of parsed transaction history, a `getProgramAccountsV2` page — that decode is CPU work that parks a tokio worker for its duration and shows up as latency on everything else scheduled there. Callers with a throughput-sensitive pipeline can now fetch and decode separately:
  - `RequestHandler::send_raw` returns the body of a successful response as `bytes::Bytes` without decoding it. Status handling and error mapping are identical to `send`; a non-2xx response is still returned as the matching `HeliusError` and never as bytes.
  - `Helius::parse_transactions_raw` and `Helius::parsed_transaction_history_raw` are `Bytes`-returning twins of the typed methods, sharing their URL construction.
  - `RpcClient::post_rpc_request_raw` returns the full JSON-RPC envelope of a DAS / RPC V2 call as `Bytes`.
  - `helius::request_handler::decode_response` and `helius::rpc_client::decode_rpc_response` are the decoding halves of `send` and `post_rpc_request`, exposed as plain functions so a body can be decoded inside `tokio::task::spawn_blocking` with exactly the semantics of the typed path (simd-json first with a serde_json fallback on the original bytes; `decode_response` maps an empty body to `T::default()`, while `decode_rpc_response` rejects an empty body or missing `result` and surfaces a JSON-RPC `error` as `HeliusError::RpcError`).
  - `examples/enhanced/get_parsed_transaction_history_raw.rs` shows the fetch-then-decode-on-the-blocking-pool pattern.
- **MEV Protect.** Opt in to [MEV Protect](https://www.helius.dev/docs/sending-transactions/mev-protect), which routes transactions away from validators statistically linked to sandwich attacks. Off by default; matches the TS SDK's `mevProtect` option.
  - `HeliusBuilder::with_mev_protect(bool)` and `Config::with_mev_protect(bool)` add `mev-protect=true` to the RPC URL, so every send through the client is protected (`send_transaction`, `send_smart_transaction`, and the async Solana client). WebSocket URLs are unaffected. `Config::mev_protect()` reports whether it is on, including for a custom RPC URL that already carries the parameter.
  - `SenderSendOptions::mev_protect` (`Option<bool>`, set with `with_mev_protect`) overrides the client setting per call for `send_smart_transaction_with_sender`, `send_and_confirm_via_sender`, and `send_bundle_with_sender`; `None` follows the client. Combined with `swqos_only`, the Sender URL is `/fast?swqos_only=true&mev-protect=true`.
  - Non-breaking: the setting is stored on `Config::endpoints.rpc` rather than in a new `Config` field, so struct-literal `Config` construction keeps compiling, and `SenderSendOptions` is already `#[non_exhaustive]`.
- **Parsed Events API.** `Helius::parsed_events()` returns a client for [Parsed Events](https://www.helius.dev/docs/parsed-events), which decodes transactions into instructions, transfers, and summaries. It matches the TS SDK's `helius.parsedEvents` namespace. Mainnet only; requires an API key.
  - `parse_transactions` (`POST /v1/parsed-events/transactions`, up to 100 signatures) returns one `ParsedTransactionResult` per signature, in order. A missing or unparseable transaction is an item with `parser_status: ParserStatus::Error` and a `parser_error`, not a failed request.
  - `get_transaction_history` (`POST /v1/parsed-events/transaction-history`) returns a page of results for an address, with `slot` / `time` bounds, a `status` filter (`ParsedEventsStatusFilter`), `min_context_slot`, and manual pagination via `pagination_token`. An empty `pagination_token` is treated as no cursor. `token_accounts` (`TokenAccountsFilter`, re-exported from `helius::types`) adds transactions that touch only the address's token accounts: `BalanceChanged` for those that change a balance, or `All`.
  - `scan` (`POST /v1/parsed-events/scan`) searches an address's history server-side and returns only the matching transactions, parsed, with the same item shape as `parse_transactions`. `ScanRequest::criteria` (serialized as `match`) matches on up to 20 programs, each narrowed by IDL instruction names and/or data discriminators, and/or on up to 20 token mints (`ScanMintMatch`; `NATIVE_SOL_MINT` matches on lamport changes). Each program and mint takes a `scope` (`ScanMatchScope`): `Address`, the default, counts only instructions and token balances involving the scanned address, and `Transaction` counts any in the transaction. It takes the history request's fields, including `status` and `token_accounts`. Each request scans up to `budget.max_scanned_transactions` (10,000 by default) and reports why it stopped in `scan.stopped_on` (`WindowEnd`, `Limit`, `Budget`, `Deadline`), with `scanned_transactions`, `matched_transactions`, `scanned_through`, and `credits_charged`. Keep calling with `pagination_token` while one is returned, even when `data` is empty. Costs 10 credits plus 1 per history page scanned. `ScanStopReason` deserializes unrecognized values as `Unknown`.
  - `scan_signatures` and `scan_count` take the same `ScanRequest` and return only `ScanSignature` rows (`signature`, `slot`, `transaction_index`, `block_time`) or only the number of matches (`scan.matched_transactions`). Both ignore `limit` and `raw_transaction` and return every match in the scanned range. They send `returnShape: "signatures"` / `"count"`; `scan` leaves it at the default.
  - Every request takes `raw_transaction: Option<RawTransactionEncoding>` (`None`, `Json`, `JsonParsed`, `Base64`) to also return each original transaction as `raw_transaction` in the `getTransaction` shape. It replaces the boolean `includeRawTransaction`, which the API keeps only for compatibility.
  - `parse_transactions_raw`, `get_transaction_history_raw`, and `scan_raw` return the body as `Bytes`, for decoding with `decode_response` off the runtime.
  - Types are in `helius::types::parsed_events` and are not glob-exported from `helius::types`, because names such as `ParseTransactionsRequest` already belong to the enhanced API.
  - The network check fails closed, so a non-mainnet client never silently receives mainnet data: a `Cluster::Devnet` client, or one whose RPC host has a `devnet` or `testnet` label, is rejected with `HeliusError::InvalidInput` before any request is sent. Custom URLs default the cluster to `Devnet`, so a mainnet custom URL needs `.with_cluster(Cluster::MainnetBeta)` on `HeliusBuilder` (the error says so). Requests always go to `https://mainnet.helius-rpc.com/v1/parsed-events`, as in the TS SDK, whatever the RPC URL; only a hand-built `Config` with a loopback RPC endpoint (as in the mockito tests) is used as-is.
  - `ParserStatus` and `ParsedTransactionStatus` deserialize unrecognized values as `Unknown` (serialized as `"UNKNOWN"`), so a status added to the API later does not fail a whole page.
  - `examples/parsed_events/` shows each method.
- **Parsed Streams client.** `ParsedStreamsClient` streams [Parsed Streams](https://www.helius.dev/docs/parsed-streams): decoded transactions filtered on the server by program, instruction name, account, or account role, with the same transfer and summary types as Parsed Events. It ports the TS SDK's `makeParsedStreamsClient` (1 credit per delivered event).
  - `helius.parsed_streams()` / `parsed_streams_with_options(options)` build a client from the `Helius` API key, with the same fail-closed mainnet check as Parsed Events. `ParsedStreamsClient::new(api_key)` / `with_options` create one standalone. A client is one connection, opened on the first subscription and shared by its clones.
  - `parsed_transaction_subscribe(filter, options)` returns a `ParsedTransactionSubscription`, a `Stream` of `Result<ParsedTransactionNotification>` with `full` (default) or `matched` details; `raw_transaction_subscribe(filter)` streams `raw` details (base58 instruction data). Dropping a subscription unsubscribes; `unsubscribe()` and `parsed_transaction_unsubscribe(id)` report whether the server confirmed it. A notification that fails to decode is yielded as `HeliusError::SerdeJson` and the stream continues.
  - Reconnects with exponential backoff (1s doubling to 30s, 10 attempts by default) and resubscribes every open filter, on any close except a policy close (1008). `ParsedStreamsOptions::with_on_reconnect` reports `{ close_code, last_slot }` once subscriptions are restored, so the gap can be backfilled from RPC; delivery is at most once. The attempt budget refills after 30s of stable uptime or a delivered notification.
  - Sends a WebSocket ping every 30s, since the server drops a connection the client has not written to for 5 minutes even while it streams. A connection with no frame for 60s, pongs included, is treated as dead and reconnected.
  - A request unanswered after 15s fails on its own; the connection and other subscriptions carry on. A subscribe acked after its timeout is unsubscribed, and a timed-out resubscribe is resent. Handshakes also time out after 15s.
  - Fails loudly instead of dropping data: a subscription ends with an error on a 1008 close (sent when the client falls more than 2048 notifications behind, or the API key or plan changes; the error includes the server's close reason), after 10,000 unread notifications (`SUBSCRIPTION_BUFFER_LIMIT`), when the server rejects its filter on resubscribe, or when reconnect attempts run out. Transient resubscribe errors (`-32001`, `-32002`, or no code) retry the reconnect instead.
  - Client messages are paced 100ms apart, under the server's 10-per-second limit. JSON-RPC errors surface as `HeliusError::RpcError` with the server's code; connection failures as `HeliusError::WebsocketClosed`.
  - Types are in `helius::types::parsed_streams`, not glob-exported, matching `parsed_events`. `examples/parsed_streams/subscribe.rs` streams Jupiter swaps.
- **RPC rebate address.** `HeliusBuilder::with_rebate_address` and `Config::with_rebate_address` set `rebate-address=<wallet>` on the RPC URL, naming the wallet that receives rebates for RPC usage, and `Config::rebate_address()` reads it back. Matches the TS SDK's `rebateAddress` option. An address already in a custom URL is replaced, and WebSocket and Sender URLs are unaffected. Unlike the TS SDK, the address is validated as a Solana address, returning `HeliusError::InvalidInput` instead of silently losing rebates to a typo.
- `HeliusError` now implements `From<tokio::task::JoinError>`, mapping to `HeliusError::Unknown` with a 500 status, so the result of a `spawn_blocking` decode can be unwrapped with `??` inside a function returning the SDK's `Result`.

### Changed
- The typed request path is now `send_raw` followed by `decode_response` (and `post_rpc_request` is `post_rpc_request_raw` followed by `decode_rpc_response`), so the raw and typed paths cannot drift apart. Results and errors of the typed methods are unchanged for any response that is valid UTF-8, which every well-formed JSON response is.
- Response bodies are read as bytes rather than text, which removes a UTF-8 validation pass over every payload; simd-json and serde_json validate what they consume. **One edge case is stricter as a result:** a 2xx body containing bytes that are not valid UTF-8 previously had them replaced with U+FFFD by `reqwest`'s text decoding and then deserialized; it now fails with `HeliusError::SerdeJson`, since simd-json and serde_json both reject invalid UTF-8 inside strings. JSON is required to be UTF-8 (RFC 8259), so a well-formed response is unaffected. Error bodies are converted lossily (assuming UTF-8, ignoring any declared charset) for the error message.
- `bytes` is now a direct dependency. It was already in the dependency graph via `reqwest`, so no new crate is compiled.
- MEV Protect and the rebate address share one query-parameter helper on `Config`. Replacing a parameter already in a custom URL now drops just that segment from the raw query instead of re-encoding the whole query, so a signed proxy URL such as `?sig=a%20b&flag` keeps its exact encoding. `with_mev_protect(true)` on a URL that repeats `mev-protect` now collapses it to a single `mev-protect=true`.

### Fixed
- Error messages from failed requests no longer collapse to `"Unknown error"`. The shared handler now takes, in order, the first non-empty value of `error` (a string, or an object rendered as `key: value` pairs, as before), then a top-level `message`, then the HTTP status reason. This follows the TS SDK's order, except that an `error` object keeps all its fields rather than only `message`. Gateway errors such as `{"message": "Plan does not include this endpoint"}` now surface their message, and a JSON body with neither field, or an empty body, reports the status reason (e.g. `Forbidden`) instead of `"Unknown error"` or an empty string. A body that is a JSON string, or not JSON at all, is used as the message as-is, and whitespace-only values count as empty. Applies to every endpoint that goes through `RequestHandler` and to the Sender `/fast`, `/ping`, and bundle error paths (which keep their 200-character limit); error variants are unchanged.
- **A malformed or empty RPC response no longer reads as "not found".** `post_rpc_request`, and so every DAS and RPC V2 method, returned `Ok(None)` (e.g. from `get_asset`) for an HTTP 200 body that was empty or carried neither `result` nor `error`, so a broken response looked like a missing asset and could be cached or left unretried. Both cases now return `HeliusError::RpcError`. An explicit `"result": null` still returns `Ok(None)`.
- **Pre-confirmation notifications for Transaction v1 were dropped.** `PreconfNotification::from_frame` decoded the payload with `bincode`, which cannot read the v1 wire format, so v1 notifications were logged as decode errors and never delivered. It now decodes with `wincode`, which reads legacy, v0, and v1 transactions; legacy and v0 decoding is unchanged.

### Deprecated
- The Enhanced Transactions API methods `Helius::parse_transactions`, `parse_transactions_raw`, `parsed_transaction_history`, and `parsed_transaction_history_raw` are deprecated in favor of `Helius::parsed_events()`. The API is in maintenance mode. They keep working, and devnet code should keep using them, since Parsed Events is mainnet only. See the [migration guide](https://www.helius.dev/docs/parsed-events/guides/migrate-from-enhanced-transactions). In short, `parse_transactions` maps to `parsed_events().parse_transactions` and `parsed_transaction_history` to `parsed_events().get_transaction_history`, with these differences:
  - `commitment` defaults to `confirmed` (was `finalized`); pass `ParsedEventsCommitment::Finalized` to keep the old behavior.
  - `limit` defaults to 100 (was 10).
  - History requires a wallet address; program-wide scans and the `source` / `transaction_type` filters are not supported (filter client-side on `parsed.summary`).
  - Results are wrapped: `{ signature, parser_status, parsed, parser_error }`, and history pages are `{ data, pagination_token }`.
  - Parsed Events is mainnet only, so devnet code should stay on the enhanced methods for now.

## [3.0.1] - 2026-09-21

Dependency-only release. There are no source changes; 3.0.1 exists so that a fresh `cargo build` of the crate compiles again.

### Fixed
- **A fresh build of 3.0.0 has failed to compile since Agave 4.3.0 was published on 2026-09-18.** The manifest asked for `solana-client = "4.2.1"`, a caret range that resolves to the newest 4.x release, so a fresh resolve (any new consumer, or any `cargo update`) pulled in the 4.3.0 Agave crates. Those moved to `wincode` 0.6 while the SDK still declared `wincode` 0.5, so the `SchemaWrite` impl the Transaction v1 serializer relies on came from a different crate version and `optimized_transaction.rs` no longer type-checked; the graph also carried both `solana-system-interface` 2.0 and 3.3, which broke the `system_instruction::transfer` import. Existing lockfiles that resolved before 2026-09-18 were unaffected, which is why CI stayed green. The directly consumed Agave crates (`solana-client`, `solana-account-decoder`, `solana-rpc-client-api`, `solana-transaction-status-client-types`) are now pinned to `=4.3.0`, and `wincode` (0.6.1), `solana-system-interface` (3.3.0), `solana-stake-interface` (4.4.0), and `solana-compute-budget-interface` (3.1.0) are aligned to the versions those crates use. The resolved graph now contains a single `wincode` and a single `solana-system-interface`.

### Changed
- **The minimum supported Rust version is now 1.97.1** (was 1.85.1), matching the `rust-version` declared by `solana-client` 4.3.0. In practice 3.0.0 already required this on any fresh resolve; the manifest now states it, so an older toolchain fails with a clear MSRV error instead of a compile error deep in a dependency.

## [3.0.0] - 2026-09-09

### Added
- `CreateSmartTransactionConfig::loaded_accounts_data_size_limit` and the same field on `CreateSmartTransactionSeedConfig` (both with `with_loaded_accounts_data_size_limit` builders), plus `Helius::get_compute_units_with_data_size_limit` / `get_compute_units_thread_safe_with_data_size_limit`. Sets the account-data budget a Transaction v1 carries in its message header, defaulting to `MAX_LOADED_ACCOUNTS_DATA_SIZE_BYTES` (64 MiB) — the implicit budget legacy and v0 transactions get. The limit is applied to the simulated draft as well as the final message, since simulation loads accounts too and an estimate taken under a larger budget does not hold on-chain. `CreateSmartTransactionConfig` also gains `with_v1` (previously only on the seed config), `with_lookup_tables`, `with_fee_payer`, `with_priority_fee_cap`, `with_cu_buffer_multiplier`, and `with_priority_fee_lamports_cap`. **Breaking change (minor in scope):** code constructing either config with a struct literal that enumerates every field must add the new one; literals ending in `..Default::default()` (including every example and test in this repo) are unaffected.
- `MAX_COMPUTE_UNIT_LIMIT` (1,400,000) and `MIN_COMPUTE_UNIT_LIMIT` (1,000) constants, replacing four bare `1_400_000` literals.
- `HeliusError::as_reqwest`, `HeliusError::is_timeout`, and `HeliusError::is_connect`, for classifying a transport failure without downcasting through `source()`. `as_reqwest` returns the underlying `reqwest::Error` for the `Network` and `ReqwestError` variants, giving access to `reqwest`'s own predicates (`is_decode`, `is_body`, `is_redirect`, `status`, ...). `is_connect` covers connection refused, DNS resolution failure, and TLS handshake failure — a request that never arrived, and so is safe to retry whether or not the operation is idempotent. `is_timeout` reports transport timeouts only; a confirmation poll that runs out of time is still `HeliusError::Timeout`, which is a distinct condition. Note that `HeliusError::TlsError` and `SimdJson` still hold only a formatted string, so `as_reqwest` returns `None` for a TLS *configuration* failure; giving those two variants their real errors changes their field types and so is left for the next breaking release.
- `SenderSendOptions::max_tip_lamports` (with a `with_max_tip_lamports` builder), `Helius::determine_tip_lamports_with_cap`, and the `DEFAULT_MAX_TIP_LAMPORTS` constant, for bounding the auto-derived Sender tip. `SenderSendOptions` is `#[non_exhaustive]` and constructed via `default()`/`new()` plus builders, so the new field is additive.
- `Helius::poll_transaction_confirmation_with_timeout` and the `DEFAULT_CONFIRMATION_POLL_TIMEOUT` constant, so a caller holding an overall deadline can bound a confirmation poll by the time actually remaining rather than by the fixed default. `poll_transaction_confirmation` is unchanged and delegates to it with the default.

### Changed
- **`send_and_confirm_transaction` gained `Clone + Send + 'static` bounds** on its transaction parameter (`transaction: &impl SerializableTransaction` became a named generic `T`). Each send attempt now runs on the blocking pool, which needs an owned value outliving the call frame, so the transaction is cloned per attempt. `Transaction` and `VersionedTransaction` both satisfy the bounds, so callers passing either are unaffected; a caller passing a custom `SerializableTransaction` type must add the bounds.

### Fixed
- **A Transaction v1 could be charged a priority fee for compute it was never granted.** The buffered compute-unit estimate was floored at 1,000 but never capped: simulation is limited to 1,400,000 units, so the default 1.25x safety buffer produced up to 1,750,000 for any transaction consuming more than ~1,120,000, and a caller-supplied `cu_buffer_multiplier` could push any transaction over. The runtime *clamps* an over-limit request rather than rejecting it (`solana-runtime-transaction`'s `try_into_config` applies `.min(MAX_COMPUTE_UNIT_LIMIT)` and returns `Ok`), so on legacy/v0 this was harmless — the prioritization fee is derived from the already-clamped limit. On v1 it was not: the total priority fee is carried in the message header and taken **verbatim**, while the SDK derived it from the pre-clamp compute-unit count. A transaction could therefore pay for up to 25% more compute than the 1,400,000 it was actually granted. The requested limit is now capped at `MAX_COMPUTE_UNIT_LIMIT` before the v1 fee is derived from it, across all three builders (`create_smart_transaction`, `create_smart_transaction_with_seeds`, `create_smart_transaction_without_signers`). The existing `MIN_COMPUTE_UNIT_LIMIT` floor behaviour is unchanged, including that the buffer is not applied below it. A non-finite or non-positive multiplier now falls back to the default instead of producing a garbage limit.
- **An unset Transaction v1 compute-unit limit meant a zero compute budget.** `build_v1_config` only set the field when one was supplied, and the runtime resolves a missing v1 limit with `unwrap_or(0)` — so `build_v1_transaction(.., compute_unit_limit: None, ..)` produced a transaction with no compute budget at all. The same footgun as the loaded-accounts limit below, on the sibling field in the same header config. Both budget fields are now always set, defaulting to their maximums, and a supplied value outside `1..=MAX_COMPUTE_UNIT_LIMIT` returns `HeliusError::InvalidInput`.
- **`loaded_accounts_data_size_limit` was silently ignored on legacy and v0.** Those formats have nowhere to carry it, so setting it now returns `HeliusError::InvalidInput` rather than being dropped, mirroring how `lookup_tables` is rejected on v1.
- **A zero loaded-accounts data-size limit was accepted.** `build_v1_transaction` took the limit unvalidated, and SIMD-0385 reads `0` as a zero-byte budget under which every account load fails. As with the compute-unit limit, neither the compiler nor `validate()` catches it. Values outside `1..=MAX_LOADED_ACCOUNTS_DATA_SIZE_BYTES` now return `HeliusError::InvalidInput`.
- **One bad WebSocket frame tore down every subscription on the connection.** `run_ws` owns the single stream and the whole `subscriptions` map, so any `?` or `break` in its message handler drops every subscriber's notification channel at once — and consumers just see their stream end, with no error to explain it. Several server-controlled inputs did exactly that: a non-JSON text frame, an `"id"` that is null or non-numeric (which is what a server returns for a parse or invalid-request error), a response carrying neither `result` nor `error`, a subscribe ack with no subscription id, a duplicate or late ack for an unknown request id, and one consumer dropping its receiver. A single malformed or stale frame from a flaky upstream — or a MITM — killed every live stream the client held.

  Frame handling is now scoped to the frame: an unusable frame is logged and skipped, and a failure that belongs to one waiting request is delivered to that request instead of the whole connection. Only a transport error or a close frame ends the connection. A subscriber that gives up before its ack arrives now has its orphaned server-side subscription released rather than leaked.

  A server error carrying no usable `id` is a special case: it answers one of our requests, but there is no way to tell which, and callers wait on a channel with no timeout. Every in-flight request is failed with that error, while established subscriptions are left untouched. (The old teardown freed those waiters as a side effect of dropping the whole map; keeping the connection alive means releasing them deliberately.)

  So that this does not turn a persistently broken peer into a silent spin, `MAX_CONSECUTIVE_UNUSABLE_FRAMES` (10) still ends the connection with an error after an unbroken run of unusable frames; the counter resets on any frame the client can act on.
- **Blocking Solana RPC calls ran on tokio worker threads.** `Helius::connection()` returns the *blocking* `solana_client::rpc_client::RpcClient` — itself a `block_on` wrapper around a nonblocking client and its own runtime — and 21 call sites invoked it directly from inside `async fn`s (12 in `optimized_transaction.rs`, 9 in `staking.rs`). Each one parked a tokio worker for the whole round trip, and a parked worker cannot be yielded or stolen, so enough concurrent callers starve the runtime: unrelated tasks stop making progress and a server-side caller can be taken down by ordinary traffic. Every site now runs on tokio's blocking pool via the internal `run_blocking_rpc` helper. Error mapping and serialization are unchanged at every site. The previous release fixed only the one instance that compounded with a hot loop (`get_signature_statuses` in `poll_transaction_confirmation`); this covers the rest.
- **`get_stake_accounts` filtered on the wrong authority.** The `memcmp` filter used offset 44, which is `Authorized::withdrawer` in the bincode encoding of `StakeStateV2`, not `Authorized::staker` (offset 12) as the method name and docs claim. For accounts where the two authorities differ — custodial setups, liquid staking, delegated management — this returned the wrong set: it omitted accounts the wallet controls as staker and included ones where it is only the withdrawer. A caller building a `deactivate` (which requires staker authority) against those results would have it rejected on-chain. **Behavior change:** the method now returns a different, correct set of accounts; callers who compensated for the old behavior should drop the workaround. Adds a unit test pinning both authority offsets against a serialized `StakeStateV2`, and an integration test asserting the outgoing `getProgramAccounts` filter uses offset 12. The offset table in the doc comment was also wrong in its own right and has been rewritten.
- **`poll_transaction_confirmation` spun a hot loop and blocked a tokio worker.** A status of `Processed` — the normal state in the moments right after submission — matched neither the confirmed nor the error branch and fell through to the next iteration with no sleep. Because the underlying `get_signature_statuses` is the *blocking* Solana client and that path contained no `.await`, the loop never yielded, pinning a runtime worker thread for the full 15-second timeout while issuing back-to-back RPC calls. Every send/confirm path funnels through this function, so a handful of ordinary concurrent transactions could starve the runtime of a server-side caller and trip upstream rate limits. The poll now always sleeps between checks and runs the blocking call on `spawn_blocking`. The wait is an exponential backoff (400ms, doubling to a 5s ceiling) rather than the previous fixed 5s: a flat interval would have fixed the spin at the cost of adding up to 5 seconds of latency to every successful send, since the first check almost always lands while the transaction is still `Processed`. **Request-volume trade-off:** a successful confirmation now typically costs a single `getSignatureStatuses` call rather than one made up to 5 seconds late, while a transaction that never confirms costs about six calls over the timeout instead of three. The spin this replaces could issue hundreds.
- **`send_and_confirm_transaction` discarded the send error and retried without backoff.** A failed send hit `Err(_) => continue`, so a permanently-failing transaction (a malformed one, say) was retried in a tight loop until the outer timeout and surfaced only as a generic "failed to confirm", with the actual cause thrown away. The error is now retained and returned in place of the timeout, and a 500ms pause separates send attempts. A retained error is cleared as soon as a later attempt sends successfully, so a transient early failure cannot mask a genuine confirmation timeout.
- **The `timeout` argument to `send_and_confirm_transaction` was not a real deadline.** Each confirmation poll ran its own fixed 15-second budget to completion, so a caller passing `Some(Duration::from_secs(2))` could still block for 15+ seconds. Polls are now bounded by whatever remains of the caller's deadline. `send_and_confirm_via_sender` and `send_bundle_with_sender` had the same problem with `SenderSendOptions::poll_timeout_ms` and get the same fix.
- **The `serde_json` fallback in the request handler parsed a buffer `simd_json` had already corrupted.** `simd_json` unescapes strings in place, so on a parse or schema failure the retry — and the `Raw JSON` debug log — were reading a mutated buffer rather than the response body. Any payload containing an escaped string made the fallback fail with a misleading error (typically `control character (\u0000-\u001F) found while parsing a string`) which then *replaced* the accurate `simd_json` diagnostic in the returned error. `simd_json` now gets a scratch copy and the fallback reads the original body. This restores real recovery rather than just better diagnostics: payloads `simd_json`'s serde bridge rejects but `serde_json` accepts (`u128` values, for one) were failing the whole request whenever the body also contained an escaped string.
- **The cause of a network failure was unreachable.** `HeliusError::Network`, `ReqwestError`, and `SerdeJson` wrapped the underlying error but did not mark it `#[source]`, so `std::error::Error::source()` returned `None` and the cause chain dead-ended at the `HeliusError`. `reqwest` 0.12 deliberately omits its own chain from `Display`, so the two together meant a caller learned only *that* a request failed: `Network error: error sending request for url (https://mainnet.helius-rpc.com/)`, with connection refused, DNS failure, TLS handshake failure, and timeout all indistinguishable, and nothing for `anyhow`'s `{:#}`, `eyre`, or `tracing` to print. The wrapped error is now the `source`, so the full chain (`client error (Connect)` → `tcp connect error` → `Connection refused (os error 61)`) is reachable. The `Display` strings are unchanged, so code printing `{}` keeps the message it had and gains the chain on top.
- **Transport failures against Sender and the Jito tip-floor feed were reported as `HeliusError::InvalidInput`.** Five call sites in `optimized_transaction.rs` — the Sender `/fast` send, its response decode, the tip-floor fetch and decode, and the Sender `/ping` warm-up — stringified the `reqwest::Error` into `InvalidInput`, so a refused connection to Sender surfaced as `Invalid input: Sender request error: ...`. That both discarded the cause (as above) and put a network fault in the variant a caller matches to detect its *own* bad arguments. All five now return `HeliusError::Network` with the error attached. Sender HTTP failure statuses likewise went to `InvalidInput`; they now go through `HeliusError::from_response_status`, so a Sender rate limit is `RateLimitExceeded` and an expired API key is `Unauthorized`, as they already were on every other endpoint. Those errors identify the endpoint by host and path (`slc-sender.helius-rpc.com/fast`) rather than by path alone, so the failing *region* is visible; the query string stays out of the message, as it does everywhere else, since that is where an API key would sit.
- **`HeliusError::UrlParseError` printed no detail.** Its `Display` was the fixed string `Url parse error`; it is now `URL parse error: {0}`, naming the actual `url::ParseError` (e.g. `relative URL without a base`).

### Security
- **The auto-derived Sender tip had no upper bound.** `determine_tip_lamports` read the 75th-percentile tip floor from a third-party feed (Jito's `bundles.jito.wtf` endpoint) and applied only `.max(minimum)` — a floor, never a ceiling — then paid the result as a real `system_instruction::transfer` out of the fee payer's account. `SenderSendOptions` gave the caller no way to bound it. Two consequences: an ordinary tip spike during congestion silently charged far more than the 0.001 SOL a caller expected, and a compromised or malfunctioning feed could propose an arbitrary amount, up to draining the payer into the tip account. The priority fee already had `priority_fee_cap`; the tip — larger and unconditional — had nothing.

  The derived tip is now **clamped** between the tier minimum and a ceiling, and the feed value is validated before use (non-finite, negative, and implausibly large readings are rejected with a warning and fall back to the minimum, instead of being cast straight into a transfer).

  Safe by default: `determine_tip_lamports` keeps its signature and now applies `DEFAULT_MAX_TIP_LAMPORTS` (0.01 SOL, 10x the Sender Max minimum), so existing callers are bounded without a code change. Set your own ceiling via `SenderSendOptions::with_max_tip_lamports` or `determine_tip_lamports_with_cap`. A ceiling below the tier's minimum tip is unsatisfiable and returns `HeliusError::InvalidInput` rather than silently paying above it. This bounds only the *derived* tip — a tip you build into the instructions yourself is untouched.

## [2.0.0] - 2026-08-18

### Added
- **Transaction v1 (larger transactions) support** for Agave 4.2. Transaction v1 (SIMD-0385) unlocks larger transactions — up to the new `MAX_TRANSACTION_V1_SIZE` (4,096 bytes, SIMD-0296), vs. the ~1,232-byte legacy/v0 limit. v1 carries its compute-unit limit and **total** priority fee (in lamports) in the message header config rather than in `ComputeBudget` instructions, and does not support address lookup tables.
  - `TransactionVersion` enum (`Auto` | `V1`) and a `version` field on `CreateSmartTransactionConfig` / `CreateSmartTransactionSeedConfig` (defaults to `Auto`, preserving legacy/v0 behavior). Set `TransactionVersion::V1` to build a v1 smart transaction; it flows through `create_smart_transaction`, `create_smart_transaction_with_seeds`, `send_smart_transaction`, and the Helius Sender path. A new `priority_fee_lamports_cap` field caps the absolute v1 priority fee.
  - `build_v1_transaction` low-level helper and the `MAX_TRANSACTION_V1_SIZE` constant (aliased to `solana_message::v1::MAX_TRANSACTION_SIZE`). v1 transactions are serialized with the **wincode** wire format (version byte `0x81` first, signatures as a fixed-length array last) — the format the RPC client and validators use — on both the size check and the Helius Sender submission path. bincode (used for legacy/v0) misencodes v1, so the Sender path now serializes via wincode for all versions (byte-identical to bincode for legacy/v0).
  - v1 rejects `lookup_tables` up front, adds no `ComputeBudget` instructions (they are no-ops on v1), always sets the loaded-accounts data-size limit (defaulting to `MAX_LOADED_ACCOUNTS_DATA_SIZE_BYTES`, since v1 treats an unset limit as 0), and enforces the v1 instruction/address/signature limits via `Message::validate`.
  - Compute-unit simulation is compiled as a **v1** message when building a v1 transaction, so transactions in the 1,232–4,096-byte range (the point of v1) are not rejected as oversized against the v0 size limit. The priority-fee estimate is requested via `account_keys` (the writable accounts) rather than a serialized draft, avoiding the size cap and needing no server-side v1 parsing. The per-CU estimate is converted to v1's total-lamports fee.
  - **Not yet active**: v1 is not activated on any cluster as of this release — `simulateTransaction` returns `UnsupportedVersion`, so building/sending a v1 smart transaction errors until the SIMD-0296/0385 feature gate activates.
  - **Breaking**: `get_compute_units` and `get_compute_units_thread_safe` gained a required `version: TransactionVersion` parameter (they now compile a v1 message for simulation when it is `V1`). They also now return an error when the simulation itself fails instead of proceeding with a zero compute-unit count.
  - `create_smart_transaction_without_signers` (the unsigned/offline-signing path) does not yet support v1 and returns `HeliusError::InvalidInput` when `V1` is requested.
  - **Receive side**: `max_supported_transaction_version` now defaults to `1` (was `0` / unset) on `TransactionSubscribeOptions` (enhanced WebSocket) and `GetTransactionsForAddressOptions`, so v1 transactions are returned/streamed rather than triggering a version error. Requesting a transaction newer than this value still fails fast.
  - Requires the Agave 4.2 (`solana-*` 4.x) crates. Example: `examples/transactions/create_smart_transaction_v1.rs`.
- **Pre Confirmations** (`preconfSubscribe`): new standalone `preconf::PreconfClient` for Helius's lowest-latency transaction stream, delivering scheduled transactions over WebSocket before they are shredded. Yields a stream of `PreconfNotification { version, slot, transaction_index, status, transaction, transaction_bytes }`, deserializing the bincode `VersionedTransaction` and exposing the raw bytes. Served from the Gatekeeper endpoint (`wss://beta.helius-rpc.com`). Notifications are **binary** frames (the subscribe ack is a JSON text frame); the little-endian layout is `version:u8 | slot:u64_le | transaction_index:u64_le | status:u8 | bincode(VersionedTransaction)`. The `version` byte is checked first (currently `1`; unknown versions are dropped) and `status` is exposed as the `PreconfStatus` enum (`Failed = 0`, `Success = 1`, `Unknown = 2`). Credit-based pricing (10 credits per notification). Includes `PreconfClient::connect`/`connect_with_api_key`/`shutdown`, `PreconfStream`, `CURRENT_VERSION`, and `examples/websockets/preconf_subscribe.rs`. A pre-confirmation is an early signal, not a guarantee; coverage is not continuous (scales with stake forwarding to Helius — expect gaps).
- **Sender Max bundles**: new `send_bundle_with_sender` submits up to 5 transactions to Sender Max via `sendBundle` (`params: [[base64Tx, ...], { encoding: "base64" }]`). The caller includes only the 0.001 SOL Sender tip in ≥1 transaction; Helius adds any pathway tips — callers must not add a separate pathway-specific tip. Landing is tracked per-transaction by signature (not bundle IDs / `getBundleStatuses`).
- `get_wallet_balance_at` Wallet API method for querying a wallet's balance of a specific token or native SOL at a past timestamp, datetime, or slot
- `BalanceAtQuery` enum (`Time`, `Datetime`, `Slot`) for selecting the historical point to query, plus `BalanceAtResponse`, `BalanceAtRequested`, and `BalanceAtAsOf` response types
- `RpcError` type modeling the JSON-RPC 2.0 `error` object (`code`, `message`, optional `data`), and a `HeliusError::RpcError { code, message }` variant so server-side JSON-RPC failures are surfaced with their code and description (any `data` is appended to the message)

### Changed
- **Breaking**: `RpcResponse<T>.result` changed from `T` to `Option<T>`, `RpcResponse<T>.id` changed from `String` to `Option<String>` (servers return `"id": null` on parse/invalid-request errors), and `RpcResponse<T>` gained an `error: Option<RpcError>` field, to represent JSON-RPC responses that carry an `error` instead of a `result`. Code that reads `response.result`/`response.id` directly must now handle the `Option`. This is the JSON-RPC envelope type; most callers use the high-level RPC methods (which return `T`) and are unaffected.
- **BREAKING (defaults): Sender tip tiers.** The non-SWQOS tier is now branded **Sender Max** (`swqos_only = false`) with a minimum tip of **0.001 SOL** (`MIN_TIP_LAMPORTS_MAX = 1_000_000`), up from the removed 0.0002 SOL tier. SWQOS-only (`swqos_only = true`) is unchanged at 0.000005 SOL (`MIN_TIP_LAMPORTS_SWQOS = 5_000`). `determine_tip_lamports` and `send_smart_transaction_with_sender` now floor non-SWQOS tips at 0.001 SOL.
- **Sender requirements relaxed.** `skip_preflight` is no longer mandated — it is now a caller-controlled passthrough on `SenderSendOptions` (defaults to `true` for backward compatibility, set `false` to run preflight). A priority fee is recommended but no longer documented as a hard requirement; only the tip is mandatory. Doc comments describe routing generically (multiple high-speed pathways + priority auction).
- **BREAKING (API): `SenderSendOptions` is now `#[non_exhaustive]`** and gains a public `skip_preflight: bool` field. Because the struct is `#[non_exhaustive]`, downstream code can no longer construct it with a struct literal; use `SenderSendOptions::default()` / `SenderSendOptions::new()` plus the new `with_region`/`with_swqos_only`/`with_skip_preflight`/`with_poll_timeout_ms`/`with_poll_interval_ms` builder methods. Field reads/writes on an existing value are unaffected.
- **Breaking**: Renamed `ProgramName::Unkown` to `ProgramName::Unknown`, fixing a typo that caused the variant to (de)serialize as `"UNKOWN"`. The API's real `"UNKNOWN"` never matched it and fell through to `Other("UNKNOWN")`; it now maps to/from `"UNKNOWN"` correctly.
- **Breaking**: `GetAssetsByOwner.limit` changed from `Option<i32>` to `Option<u32>`, matching the sibling `GetAssetsBy*` request structs (a page size is never negative).
- **Breaking**: `EnhancedTransaction.fee` and `EnhancedTransaction.slot` changed from `i32` to `u64`. Fees and slots are non-negative and slots already exceed `i32::MAX`'s effective headroom; `u64` also matches `TransactionSignatureEntry.slot`.
- **Breaking**: Upgraded the Solana crate dependencies from the `3.0.x` line to the Agave 4.2 set (`solana-sdk` 4.x; `solana-client`, `solana-transaction-status`, `solana-account-decoder`, `solana-rpc-client-api` 4.2.x). This is the groundwork for Transaction v1 / larger-transaction support and is a breaking change for downstreams that share Solana types — align your own `solana-*` dependencies to the 4.x line. The resolved `solana-message` exposes `VersionedMessage::V1`.
- Replaced the direct `solana-transaction-status` dependency with `solana-transaction-status-client-types`: in 4.x the parent crate's root is gated behind the `agave-unstable-api` feature, while the wire/status types the SDK uses (`EncodedTransaction`, `EncodedTransactionWithStatusMeta`, `UiTransactionStatusMeta`, `TransactionConfirmationStatus`) live in the ungated companion crate.
- Dropped the redundant direct `solana-program` dependency; `Hash` and `Pubkey` are now imported from `solana-sdk`.

### Deprecated
- `MIN_TIP_LAMPORTS_DUAL` is deprecated in favor of `MIN_TIP_LAMPORTS_MAX`. It is now an alias resolving to the Sender Max minimum (0.001 SOL), not the removed 0.0002 SOL value.

### Fixed
- Server-side JSON-RPC errors are now surfaced instead of swallowed. Solana/Helius RPC methods report method-level failures (invalid params, unknown method, transaction preflight failures, etc.) as a JSON-RPC `error` object with an HTTP 200 status. Previously `RpcResponse<T>` had no `error` field and a required `result`, so these responses failed to deserialize and returned a misleading `missing field 'result'` error, discarding the real error code and message. `post_rpc_request` now inspects `error` and returns a `HeliusError::RpcError { code, message }` carrying the server's details. Affects all DAS and RPC V2 methods.
- The paginated DAS request structs (`GetAssetsByOwner`, `GetAssetsByAuthority`, `GetAssetsByCreator`, `GetAssetsByGroup`, `GetAssetSignatures`, `GetTokenAccounts`, `GetNftEditions`) no longer serialize unset optional fields as explicit `null`s in the JSON-RPC `params`; they are now omitted via `skip_serializing_if` uniformly across the family.
- `send_and_confirm_transaction` now honors its timeout. The retry loop used `||` where it needed `&&`, so it kept retrying until *both* the timeout elapsed *and* the blockhash expired instead of stopping as soon as either did. The timeout error message now reflects the actual configured duration rather than a hardcoded "60s".
- `get_withdrawable_amount` no longer reports a stake account as withdrawable one epoch early. A stake deactivated in epoch N is still cooling down during epoch N; the check now uses `>=` so funds are only reported withdrawable once `current_epoch > deactivation_epoch`.
- `create_smart_transaction_with_seeds` now returns `HeliusError::InvalidInput` on a keypair-from-seed failure instead of panicking via `expect`, matching its documented `# Errors` contract.
- `poll_transaction_confirmation` no longer panics if `getSignatureStatuses` returns an empty `value` array (e.g. from a misbehaving provider); a missing status entry is now treated as "not yet confirmed" and retried.
- Hardened per-request URL construction across the Wallet, Webhook, enhanced-transaction, and admin APIs (and `post_rpc_request`): `Url::parse` failures now propagate as `HeliusError::UrlParseError` instead of panicking via `expect`. In practice the `url` parser tolerates the interpolated values, so this is defensive; behavior is unchanged for all valid inputs.
- The auto-paginating `get_all_program_accounts` and `get_all_token_accounts_by_owner` helpers can no longer loop forever against a misbehaving server. They now stop when the pagination cursor stops advancing (the same key is returned) and are bounded by a page cap, logging a warning rather than truncating silently. The cap defaults to `DEFAULT_MAX_AUTO_PAGINATION_PAGES` (10,000) and is overridable per call via the new `max_pages` field on `GetProgramAccountsV2Config` / `GetTokenAccountsByOwnerV2Config` (client-side only; not sent to the server).
- `RequestHandler::handle_response` no longer silently swallows a response body-read failure. A mid-body network error previously became an empty string, which deserialized to `T::default()` on a 2xx (a bogus "success"); it now propagates as `HeliusError::Network`.
- `get_stake_accounts` now uses `get_program_ui_accounts_with_config` and decodes the returned UI accounts back into `Account`. The previous `get_program_accounts_with_config` method was removed in solana-client 4.x.

## [1.1.0] - 2026-04-29

### Added
- `TransactionSignatureEntry` struct with typed fields (`signature`, `slot`, `transaction_index`, `err`, `memo`, `block_time`, `confirmation_status`) for the `signatures` response mode of `getTransactionsForAddress`
- `FullTransactionEntry` struct with typed fields (`slot`, `transaction_index`, `transaction`, `meta`, `block_time`) for the `full` response mode, matching the Helius OpenAPI spec
- `TransactionEntry` enum with `Signature`, `Full`, and `Unknown` variants for type-safe access with a fallback for forward compatibility
- `FullTransactionNotification` struct for full-mode `transactionSubscribe` payloads, including `transaction`, `signature`, `slot`, and `transaction_index`
- Admin API support via `get_project_usage`, including typed project usage models, tests, examples, and docs
- `simd-json` parser on the HTTP response hot path for ~20–25% faster deserialization on DAS-shaped payloads. Falls back to `serde_json` automatically when `simd-json` rejects a payload, so behavior is unchanged for all callers
- `HeliusError::SimdJson` variant for `simd-json` parser failures

### Changed
- **Breaking**: `GetTransactionsForAddressResponse.data` changed from `Vec<serde_json::Value>` to `Vec<TransactionEntry>`, providing typed access to transaction data instead of raw JSON
- **Breaking**: `TransactionNotification` changed from a struct to an enum with `Full`, `Signature`, and `Unknown` variants to support all `transactionSubscribe` detail modes. Code that accessed `event.signature` or `event.transaction` directly must now match on the variant first.

### Fixed
- `transactionSubscribe` with `transactionDetails: "signatures"` no longer causes a decode error due to the missing `transaction` field

## [1.0.1] - 2026-03-20

### Changed
- Replaced `println!`/`eprintln!` in library code with `log` crate macros (`info!`, `warn!`, `error!`, `debug!`) so consumers can capture SDK diagnostics as structured logs
- Added Wallet API to README

### Fixed
- Smart transaction confirmation now surfaces on-chain `TransactionError`s immediately instead of retrying until timeout

## [1.0.0] - 2026-03-12

### Added
- `toggle_webhook` method to enable or disable a webhook without deleting it (PATCH `/v0/webhooks/{webhookID}`)
- `ToggleWebhookRequest` type for the toggle webhook endpoint
- `active` field on the `Webhook` struct indicating whether the webhook is actively receiving deliveries
- `HeliusBuilder` for flexible client configuration (custom timeouts, TLS, connection settings)
- ZK Compression support: 20+ new RPC methods for compressed accounts, token accounts, balances, proofs, and signatures
- Wallet API support: identity, balances, transfers, transaction history, and funding source endpoints
- `llms.txt` for improved AI discoverability
- `AGENTS.md` and `CLAUDE.md` contributing guides for AI agents
- GitHub issue templates for bug reports and feature requests
- Extensive doc comments and code documentation across the codebase
- Migration guide (`MIGRATION.md`) for upgrading from 0.x to 1.0

### Changed
- **Breaking**: Client creation is now handled via `HeliusBuilder::new()` for advanced configuration; `Helius::new()`, `Helius::new_async()`, and `Helius::new_with_url()` remain available as convenience constructors
- **Breaking**: `Config.api_key` changed from `String` to `Option<ApiKey>` with type-safe validation
- Improved SOL to lamports conversion with overflow and precision validation

### Removed
- **Breaking**: Deprecated Jito methods removed (`add_tip_instruction`, `create_smart_transaction_with_tip`, `send_jito_bundle`, `get_bundle_statuses`, `send_smart_transaction_with_tip`, `send_smart_transaction_with_seeds_and_tip`); use Helius Sender instead
- **Breaking**: Removed 5 legacy constructors (`new_with_commitment`, `new_with_async_solana`, `new_with_async_solana_and_commitment`, `new_with_ws`, `new_with_ws_with_timeouts`); use `HeliusBuilder` instead

### Fixed
- `UiTransactionEncoding` variants now serialize correctly as lowercase (`"json"`, `"jsonParsed"`) instead of PascalCase (`"Json"`, `"JsonParsed"`)
- Versioned (v0) smart transactions now produce correct signature ordering when the fee payer differs from the provided signers

## [0.5.1] - 2026-01-19

### Added
- SDK version tracking via `User-Agent` header on all outgoing HTTP requests

### Changed
- Renamed `include_token_accounts` field to `token_accounts` for consistency

## [0.5.0] - 2026-01-08

### Added
- `include_token_accounts` support for `get_token_accounts_for_address`
- RPC methods reference section in `README.md`

## [0.4.1] - 2025-12-20

### Added
- `get_transaction_for_address` RPC method with filter support

### Fixed
- Type mismatch in enhanced WebSocket transaction example
- Clippy warnings following Solana dependency update

### Changed
- Updated Solana dependencies

## [0.3.2] - 2025-09-22

### Added
- `cu_buffer_multiplier` option for compute unit management in smart transactions
- Commitment level options for client initialization
- Explicit request ID in JSON-RPC requests for better tracking and debugging

### Fixed
- Error thrown on compute unit simulation failure instead of silently proceeding

## [0.3.1] - 2025-09-03

### Added
- RPC V2 methods: `get_all_program_accounts` and `get_all_token_accounts_by_owner`

### Fixed
- Module inception errors in the codebase structure

## [0.3.0] - 2025-08-25

### Added
- Helius Sender support for ultra-low-latency transaction submission
- Staking functionality: stake account creation, delegation, unstaking, and withdrawal
- WebSocket devnet cluster support

### Changed
- Default sender endpoint updated for improved reliability
- Priority fee estimation now uses an unsigned pre-flight transaction for better accuracy

### Deprecated
- Jito methods marked with `#[deprecated]`; use Helius Sender instead

### Removed
- Mint API support

### Fixed
- Made `asset_id` field in `GroupDefinition` optional

## [0.2.6] - 2025-04-14

### Changed
- Improved `Metadata` type with better field handling

### Fixed
- `native-tls` and `rustls` are now properly optional features; the `reqwest` and `tokio-tungstenite` TLS dependencies are no longer forced

## [0.2.5] - 2025-02-24

### Changed
- Updated Solana dependencies from 1.18.x to 2.0.x

## [0.2.3] - 2024-12-05

### Fixed
- Minor bug fixes and stability improvements

## [0.2.0] - 2024-06-04

### Added
- Enhanced WebSocket (Geyser) support for real-time transaction and account streaming
- Async Solana client via `Helius::new_async()` with confirmed commitment level
- `create_smart_transaction` for building smart transactions separately from sending
- Multiple signer support for smart transactions via `SmartTransactionConfig`
- Webhook usage examples

### Changed
- Improved `send_smart_transaction` with better priority fee handling

## [0.1.5] - 2024-05-29

### Added
- Webhook address management examples: `append_address_to_webhook`, `remove_address_from_webhook`

### Changed
- Improved `send_smart_transaction` reliability and error handling

## [0.1.4] - 2024-05-26

### Added
- Versioned transaction support in smart transaction building and sending

## [0.1.3] - 2024-05-20

### Added
- Transaction history pagination support
- Option to supply a custom `reqwest::Client` to `HeliusFactory`

### Fixed
- Priority fee estimate levels (`Min`, `Recommended`)
- Various bug fixes and stability improvements

## [0.1.2] - 2024-05-10

### Added
- `remove_addresses_from_webhook` for bulk address removal
- Documentation updates

## [0.1.1] - 2024-05-08

### Added
- Webhook CRUD: create, edit, get, delete, and list webhooks
- `CONTRIBUTIONS.md` contributing guide
- Formatting check in CI workflow
- `get_latest_blockhash` example

### Changed
- Crate renamed to `helius` on crates.io

## [0.1.0] - 2024-04-17

### Added
- Initial release of the Helius Rust SDK
- `Helius` client with `Config`, `HeliusFactory`, and embedded Solana RPC client
- `HeliusError` enum with typed error variants and `Result<T>` type alias
- DAS API methods: `get_asset`, `get_asset_batch`, `get_asset_proof`, `get_asset_proof_batch`, `get_assets_by_authority`, `get_assets_by_owner`, `get_assets_by_creator`, `get_assets_by_group`, `search_assets`, `get_token_accounts`, `get_signatures_for_asset`, `get_nft_editions`
- `get_rwa_asset` RPC method
- Enhanced transaction parsing: `parse_transactions`, `parsed_transaction_history`
- Priority fee estimation via `get_priority_fee_estimate`
- Mint API: minting compressed NFTs
- Utility functions (`make_keypairs`, `deserialize_str_to_number`)
- Integration test suite using `mockito`
- GitHub Actions CI workflow

[Unreleased]: https://github.com/helius-labs/helius-rust-sdk/compare/v5.0.0...HEAD
[5.0.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v4.0.0...v5.0.0
[4.0.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v3.1.0...v4.0.0
[3.1.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v3.0.1...v3.1.0
[3.0.1]: https://github.com/helius-labs/helius-rust-sdk/compare/v3.0.0...v3.0.1
[3.0.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v2.0.0...v3.0.0
[2.0.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v1.1.0...v2.0.0
[1.1.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v1.0.1...v1.1.0
[1.0.1]: https://github.com/helius-labs/helius-rust-sdk/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.5.1...v1.0.0
[0.5.1]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.3.2...v0.4.1
[0.3.2]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.2.6...v0.3.0
[0.2.6]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.2.3...v0.2.5
[0.2.3]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.2.0...v0.2.3
[0.2.0]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.1.5...v0.2.0
[0.1.5]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/helius-labs/helius-rust-sdk/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/helius-labs/helius-rust-sdk/releases/tag/v0.1.0
