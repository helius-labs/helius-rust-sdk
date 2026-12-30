use crate::error::{HeliusError, Result};
use crate::rpc_client::RpcClient;
use crate::types::{ApiKey, Cluster, HeliusEndpoints, MintApiAuthority};
use crate::utils::is_valid_solana_address;
use crate::websocket::EnhancedWebsocket;
use crate::Helius;
use reqwest::Client;
use solana_client::nonblocking::rpc_client::RpcClient as AsyncSolanaRpcClient;
use std::sync::Arc;
use url::Url;

/// Query parameter that opts an RPC or Sender request in to MEV Protect.
const MEV_PROTECT_PARAM: &str = "mev-protect";

/// Query parameter naming the wallet that receives RPC rebates.
const REBATE_ADDRESS_PARAM: &str = "rebate-address";

/// Configuration settings for the Helius client
///
/// `Config` contains all the necessary parameters needed to configure and authenticate the `Helius` client to interact with a specific Solana cluster
#[derive(Clone)]
pub struct Config {
    /// Optional API key for authentication.
    /// Required for webhooks, enhanced transactions, the Wallet API, the Admin API, and other Helius-hosted endpoints.
    pub api_key: Option<ApiKey>,
    /// The target Solana cluster the client will interact with
    pub cluster: Cluster,
    /// The endpoints associated with the specified `cluster`. Note these endpoints are automatically determined based on the cluster to ensure requests
    /// are made to the correct cluster
    pub endpoints: HeliusEndpoints,
    /// Custom RPC URL if provided (for debugging/logging)
    pub custom_url: Option<String>,
}

/// Checks that `address` is a Solana address, returning it trimmed.
///
/// A rebate address is validated because a mistyped one would otherwise lose the rebates without
/// any error.
pub(crate) fn validate_rebate_address(address: &str) -> Result<&str> {
    let address = address.trim();
    if is_valid_solana_address(address) {
        Ok(address)
    } else {
        Err(HeliusError::InvalidInput(format!(
            "Invalid rebate address {address:?}: expected a base58 Solana wallet address"
        )))
    }
}

/// Checks that a URL path segment identifier (`project_id`, `webhook_id`, `address`) is non-empty
/// and contains only ASCII alphanumerics, `-`, or `_` (rejecting whitespace padding, dot segments,
/// and raw or percent-encoded path/query separators).
pub(crate) fn validate_path_id<'a>(id: &'a str, field: &str) -> Result<&'a str> {
    if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        Ok(id)
    } else {
        Err(HeliusError::InvalidInput(format!(
            "Invalid {field} {id:?}: expected a non-empty ASCII alphanumeric, '-', or '_' identifier"
        )))
    }
}

/// Checks that a wallet URL path segment identifier (`wallet`) is a base58 address or domain name
/// (e.g. `toly.sol`, `café.sol`, `🍕.sol`): one or more non-empty `.`-separated labels containing
/// ASCII alphanumerics, `-`, `_`, or non-ASCII characters that are neither whitespace nor control
/// characters (rejecting empty inputs, leading/trailing/consecutive dots, whitespace, control
/// characters, and raw or percent-encoded path/query separators).
pub(crate) fn validate_wallet_path_id<'a>(id: &'a str, field: &str) -> Result<&'a str> {
    if !id.is_empty()
        && id.split('.').all(|label| {
            !label.is_empty()
                && label.chars().all(|c| {
                    if c.is_ascii() {
                        c.is_ascii_alphanumeric() || c == '-' || c == '_'
                    } else {
                        !c.is_whitespace() && !c.is_control()
                    }
                })
        })
    {
        Ok(id)
    } else {
        Err(HeliusError::InvalidInput(format!(
            "Invalid {field} {id:?}: expected a non-empty wallet address or domain identifier"
        )))
    }
}

/// Whether a raw `key=value` query segment names `key`, comparing the decoded key
fn query_segment_has_key(segment: &str, key: &str) -> bool {
    url::form_urlencoded::parse(segment.as_bytes())
        .next()
        .is_some_and(|(k, _)| k == key)
}

impl Config {
    /// Creates a new configuration for the `Helius` client
    ///
    /// # Arguments
    /// * `api_key` - A string slice that holds the API key necessary for authenticating the client
    /// * `cluster` - The Solana cluster to interact with
    ///
    /// # Returns
    /// An instance of `Config` if successful
    ///
    /// # Errors
    /// Returns `HeliusError::InvalidInput` if the `api_key` is empty
    ///
    /// # Deprecated
    /// Use `HeliusBuilder` for more flexible configuration:
    /// ```ignore
    /// use helius::HeliusBuilder;
    /// use helius::types::Cluster;
    ///
    /// let helius = HeliusBuilder::new()
    ///     .with_api_key("key")?
    ///     .with_cluster(Cluster::MainnetBeta)
    ///     .build()
    ///     .await?;
    /// ```
    pub fn new(api_key: &str, cluster: Cluster) -> Result<Self> {
        let endpoints: HeliusEndpoints = HeliusEndpoints::for_cluster(&cluster);

        Ok(Config {
            api_key: Some(ApiKey::new(api_key)?),
            cluster,
            endpoints,
            custom_url: None,
        })
    }

    /// Checks if an API key is available.
    pub fn has_api_key(&self) -> bool {
        self.api_key.is_some()
    }

    /// Gets the API key or returns an error with helpful guidance.
    ///
    /// Use this in methods that require authentication.
    ///
    /// # Errors
    /// Returns `HeliusError::InvalidInput` if no API key is configured.
    pub fn require_api_key(&self, feature: &str) -> Result<&ApiKey> {
        self.api_key.as_ref().ok_or_else(|| {
            HeliusError::InvalidInput(format!(
                "API key is required for {}. \
                 Initialize with HeliusBuilder::new().with_api_key(\"your-key\")",
                feature
            ))
        })
    }

    /// Turns [MEV Protect](https://www.helius.dev/docs/sending-transactions/mev-protect) on or off
    /// for this configuration.
    ///
    /// MEV Protect routes transactions away from validators statistically linked to sandwich
    /// attacks. Enabling it sets `mev-protect=true` on the RPC endpoint, so it covers every send
    /// made through a client built from this config (`send_transaction`, `send_smart_transaction`,
    /// and friends), and it becomes the default for the Sender helpers
    /// (`send_smart_transaction_with_sender`, `send_and_confirm_via_sender`,
    /// `send_bundle_with_sender`), which can override it per call with
    /// [`SenderSendOptions::with_mev_protect`](crate::types::SenderSendOptions::with_mev_protect).
    /// WebSocket connections are unaffected. Off by default.
    ///
    /// The setting is stored on `endpoints.rpc` rather than in a field of its own, so call this
    /// after any change to `endpoints`. Disabling it removes the parameter from that URL.
    ///
    /// # Example
    /// ```rust
    /// use helius::config::Config;
    /// use helius::types::Cluster;
    ///
    /// let config = Config::new("your_api_key", Cluster::MainnetBeta)
    ///     .unwrap()
    ///     .with_mev_protect(true);
    /// assert!(config.mev_protect());
    /// ```
    pub fn with_mev_protect(mut self, enabled: bool) -> Self {
        self.set_rpc_query_param(MEV_PROTECT_PARAM, enabled.then_some("true"));
        self
    }

    /// Whether MEV Protect is on, i.e. whether the RPC endpoint carries `mev-protect=true`.
    ///
    /// This is also true for a custom RPC URL that already includes the parameter.
    pub fn mev_protect(&self) -> bool {
        Url::parse(&self.endpoints.rpc)
            .map(|url| {
                url.query_pairs()
                    .any(|(key, value)| key == MEV_PROTECT_PARAM && value == "true")
            })
            .unwrap_or(false)
    }

    /// Sets the wallet that receives rebates for RPC usage through this configuration.
    ///
    /// Sets `rebate-address=<address>` on the RPC endpoint, replacing any rebate address already
    /// there, so every RPC request made through a client built from this config carries it.
    /// WebSocket and Sender requests are unaffected. Matches the TS SDK's `rebateAddress` option.
    ///
    /// Like [`with_mev_protect`](Self::with_mev_protect), the setting is stored on
    /// `endpoints.rpc`, so call this after any change to `endpoints`.
    ///
    /// # Errors
    /// Returns `HeliusError::InvalidInput` if `address` is not a valid Solana address, since a
    /// mistyped address would otherwise lose the rebates without any error.
    ///
    /// # Example
    /// ```rust
    /// use helius::config::Config;
    /// use helius::types::Cluster;
    ///
    /// let config = Config::new("your_api_key", Cluster::MainnetBeta)
    ///     .unwrap()
    ///     .with_rebate_address("he1iusunGwqrNtafDtLdhsUQDFvo13z9sUa36PauBtk")
    ///     .unwrap();
    /// assert_eq!(config.rebate_address().as_deref(), Some("he1iusunGwqrNtafDtLdhsUQDFvo13z9sUa36PauBtk"));
    /// ```
    pub fn with_rebate_address(mut self, address: impl AsRef<str>) -> Result<Self> {
        let address = validate_rebate_address(address.as_ref())?;
        self.set_rpc_query_param(REBATE_ADDRESS_PARAM, Some(address));
        Ok(self)
    }

    /// The wallet that receives RPC rebates, i.e. the `rebate-address` on the RPC endpoint.
    ///
    /// This also reads a rebate address already present in a custom RPC URL. If such a URL
    /// repeats the parameter, the first value is returned.
    ///
    /// # Example
    /// ```rust
    /// use helius::config::Config;
    /// use helius::types::Cluster;
    ///
    /// let config = Config::new("your_api_key", Cluster::MainnetBeta).unwrap();
    /// assert_eq!(config.rebate_address(), None);
    /// ```
    pub fn rebate_address(&self) -> Option<String> {
        Url::parse(&self.endpoints.rpc).ok().and_then(|url| {
            url.query_pairs()
                .find(|(key, _)| key == REBATE_ADDRESS_PARAM)
                .map(|(_, value)| value.into_owned())
        })
    }

    /// Sets `key` on the RPC endpoint's query to `value`, or removes it when `value` is `None`.
    ///
    /// Every other parameter of a custom URL's query is left exactly as written: existing `key`
    /// segments are dropped from the raw query string rather than the query being re-encoded,
    /// and the new value is appended. A query that already holds `key=value` once is left
    /// untouched.
    fn set_rpc_query_param(&mut self, key: &str, value: Option<&str>) {
        let mut url = Url::parse(&self.endpoints.rpc).expect("Config endpoints should always be valid URLs");

        let existing: Vec<String> = url
            .query_pairs()
            .filter(|(k, _)| k == key)
            .map(|(_, v)| v.into_owned())
            .collect();
        if existing.iter().map(String::as_str).eq(value) {
            return;
        }

        if !existing.is_empty() {
            let kept: String = url
                .query()
                .unwrap_or_default()
                .split('&')
                .filter(|segment| !segment.is_empty() && !query_segment_has_key(segment, key))
                .collect::<Vec<&str>>()
                .join("&");
            url.set_query((!kept.is_empty()).then_some(kept.as_str()));
        }
        if let Some(value) = value {
            url.query_pairs_mut().append_pair(key, value);
        }

        self.endpoints.rpc = url.to_string();
    }

    /// Builds an RPC URL with authentication.
    ///
    /// Appends api-key query parameter only if key is present.
    pub fn build_rpc_url(&self) -> String {
        self.build_url(&self.endpoints.rpc)
    }

    /// Builds an API URL with authentication.
    pub fn build_api_url(&self) -> String {
        self.build_url(&self.endpoints.api)
    }

    /// Internal: Builds a URL with optional API key parameter.
    fn build_url(&self, base: &str) -> String {
        let mut url = Url::parse(base).expect("Config endpoints should always be valid URLs");

        if let Some(ref key) = self.api_key {
            url.query_pairs_mut().append_pair("api-key", key.as_str());
        }

        url.to_string()
    }

    pub fn rpc_client_with_reqwest_client(&self, client: Client) -> Result<RpcClient> {
        RpcClient::new(Arc::new(client), Arc::new(self.clone()))
    }

    /// Creates a basic Helius client from this configuration
    ///
    /// # Returns
    /// A `Result` containing a Helius client with basic RPC capabilities
    pub fn create_client(self) -> Result<Helius> {
        let client: Client = Client::builder().build().map_err(HeliusError::ReqwestError)?;
        let rpc_client: Arc<RpcClient> = Arc::new(self.rpc_client_with_reqwest_client(client.clone())?);

        Ok(Helius {
            config: Arc::new(self),
            client,
            rpc_client,
            async_rpc_client: None,
            ws_client: None,
        })
    }

    /// Creates a Helius client with async Solana capabilities
    ///
    /// # Returns
    /// A `Result` containing a Helius client with both RPC and async Solana capabilities
    pub fn create_client_with_async(self) -> Result<Helius> {
        let client: Client = Client::builder().build().map_err(HeliusError::ReqwestError)?;
        let rpc_url = self.build_rpc_url();

        let async_solana_client: Arc<AsyncSolanaRpcClient> = Arc::new(AsyncSolanaRpcClient::new(rpc_url));
        let rpc_client: Arc<RpcClient> = Arc::new(self.rpc_client_with_reqwest_client(client.clone())?);

        Ok(Helius {
            config: Arc::new(self),
            client,
            rpc_client,
            async_rpc_client: Some(async_solana_client),
            ws_client: None,
        })
    }

    /// Creates a Helius client with websocket support
    ///
    /// # Arguments
    /// * `ping_interval_secs` - Optional duration in seconds between ping messages
    /// * `pong_timeout_secs` - Optional duration in seconds to wait for pong response
    ///
    /// # Returns
    /// A `Result` containing a Helius client with websocket support
    pub async fn create_client_with_ws(
        self,
        ping_interval_secs: Option<u64>,
        pong_timeout_secs: Option<u64>,
    ) -> Result<Helius> {
        let client: Client = Client::builder().build().map_err(HeliusError::ReqwestError)?;
        let rpc_client: Arc<RpcClient> = Arc::new(self.rpc_client_with_reqwest_client(client.clone())?);

        let api_key = self.require_api_key("WebSocket connections")?;
        let wss: String = EnhancedWebsocket::get_url(&self.cluster, api_key.as_str())?;
        let ws_client: Arc<EnhancedWebsocket> =
            Arc::new(EnhancedWebsocket::new(&wss, ping_interval_secs, pong_timeout_secs).await?);

        Ok(Helius {
            config: Arc::new(self),
            client,
            rpc_client,
            async_rpc_client: None,
            ws_client: Some(ws_client),
        })
    }

    /// Creates a full-featured Helius client with both async and websocket support
    ///
    /// # Arguments
    /// * `ping_interval_secs` - Optional duration in seconds between ping messages
    /// * `pong_timeout_secs` - Optional duration in seconds to wait for pong response
    ///
    /// # Returns
    /// A `Result` containing a fully-featured Helius client
    pub async fn create_full_client(
        self,
        ping_interval_secs: Option<u64>,
        pong_timeout_secs: Option<u64>,
    ) -> Result<Helius> {
        let client: Client = Client::builder().build().map_err(HeliusError::ReqwestError)?;
        let rpc_client: Arc<RpcClient> = Arc::new(self.rpc_client_with_reqwest_client(client.clone())?);

        // Setup async client
        let rpc_url = self.build_rpc_url();
        let async_solana_client = Arc::new(AsyncSolanaRpcClient::new(rpc_url));

        // Setup websocket
        let api_key = self.require_api_key("WebSocket connections")?;
        let wss: String = EnhancedWebsocket::get_url(&self.cluster, api_key.as_str())?;
        let ws_client: Arc<EnhancedWebsocket> =
            Arc::new(EnhancedWebsocket::new(&wss, ping_interval_secs, pong_timeout_secs).await?);

        Ok(Helius {
            config: Arc::new(self),
            client,
            rpc_client,
            async_rpc_client: Some(async_solana_client),
            ws_client: Some(ws_client),
        })
    }

    pub fn mint_api_authority(&self) -> MintApiAuthority {
        MintApiAuthority::from_cluster(&self.cluster)
    }
}
