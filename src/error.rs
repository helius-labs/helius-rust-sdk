use reqwest::{Error as ReqwestError, StatusCode};
use serde_json::Error as SerdeJsonError;
use solana_client::client_error::ClientError;
use solana_message::CompileError;
use solana_sdk::{sanitize::SanitizeError, signature::SignerError};
use solana_transaction_error::TransactionError;
use thiserror::Error;

/// Represents all possible errors returned by the `Helius` client
///
/// This enum provides a detailed categorization of various error scenarios, ranging from network failures to data serialization issues
#[derive(Debug, Error)]
pub enum HeliusError {
    /// Indicates an improperly formatted request
    ///
    /// This error occurs when the request parameters do not meet the expected format, are missing required fields,
    /// or contain invalid data
    #[error("Bad request to {path}: {text}")]
    BadRequest { path: String, text: String },

    /// Represents errors from the Solana client
    ///
    /// This captures errors from the Solana client library
    #[error("Solana client error: {0}")]
    ClientError(#[from] ClientError),

    /// Indicates that a client has not been initialized
    ///
    /// Returned when accessing `async_connection()` without enabling async via `HeliusBuilder` or `new_async()`
    #[error("Client not initialized: {text}")]
    ClientNotInitialized { text: String },

    /// Represents compile errors from the Solana SDK
    ///
    /// This captures all compile errors thrown by the Solana SDK
    #[error("Compile error: {0}")]
    CompileError(#[from] CompileError),

    /// Represents errors that occur internally with Helius and our servers
    ///
    /// If the server encounters an unexpected condition that prevents it from fulfilling the request, this error is returned.
    /// It includes the HTTP status code and a more detailed message about what went wrong.
    /// If you are seeing this error continually, please reach out to Helius support.
    #[error("Internal server error: {code} - {text}")]
    InternalError { code: StatusCode, text: String },

    /// Indicates that a required input was either missing or invalid.
    ///
    /// This error is used for scenarios where user input does not conform to expected values, such as an empty string for an API key
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Covers general network failures
    ///
    /// This could range from DNS resolution failures, lost connections, issues with Solana, or any issue that prevents the client from reaching the server
    ///
    /// The underlying [`reqwest::Error`] is retained as the error's [`std::error::Error::source`],
    /// so its own cause chain (hyper, the connector, the OS error) is reachable. `reqwest` does not
    /// include that chain in its `Display`, so printing this error alone reports only *that* the
    /// request failed — print the chain (e.g. `anyhow`'s `{:#}`) or walk `source()` to see why.
    /// [`HeliusError::is_timeout`] and [`HeliusError::is_connect`] classify the common cases
    /// without a downcast
    ///
    /// Note that a chain-printing consumer repeats the wrapped error's message once, because this
    /// variant's own `Display` embeds it. That is deliberate: dropping it would leave anything
    /// printing plain `{}` with no detail at all
    #[error("Network error: {0}")]
    Network(#[source] ReqwestError),

    /// Indicates the requested resource was not found
    ///
    /// This error can occur if a specified identifier does not match any existing entities known to the server
    #[error("Not found: {text}")]
    NotFound { text: String },

    /// Indicates too many requests are sent in a given amount of time
    ///
    /// This error includes the path to help identify a throttled request. Please visit https://www.helius.dev/docs/billing/rate-limits to see all the
    /// current rate limits for each standard plan
    #[error("Too many requests made to {path}")]
    RateLimitExceeded { path: String },

    /// Indicates an error from the underlying HTTP client (i.e., reqwest)
    ///
    /// This captures errors from the `reqwest` library specifically. As with
    /// [`HeliusError::Network`], the underlying [`reqwest::Error`] is retained as this error's
    /// [`std::error::Error::source`]
    #[error("Request error: {0}")]
    ReqwestError(#[source] ReqwestError),

    /// Represents a JSON-RPC error returned by the server in the response body
    ///
    /// Solana and Helius RPC methods report method-level failures (invalid params, unknown
    /// method, transaction preflight failures, etc.) as a JSON-RPC error object with an HTTP
    /// 200 status rather than an HTTP error code. The `code` follows the JSON-RPC convention
    /// (e.g. `-32602` for invalid params) and `message` carries the server's description,
    /// including any structured `data` the server supplied
    ///
    /// A `code` of `0` is a client-side sentinel (not a server code) used when a response
    /// contained neither a `result` nor an `error` object, a `result` of the wrong type, or an
    /// `error` object without a code
    #[error("RPC error (code {code}): {message}")]
    RpcError { code: i64, message: String },

    /// Occurs during the serialization or deserialization of JSON data
    ///
    /// If the JSON data cannot be encoded or decoded, this error will be thrown, typically indicating an issue with the data structure
    ///
    #[error("Serialization / Deserialization error: {0}")]
    SerdeJson(#[source] SerdeJsonError),

    /// Occurs during high-performance JSON parsing via `simd-json`
    ///
    /// Returned when `simd-json` fails to deserialize a response body. Falls under the same
    /// category as [`HeliusError::SerdeJson`] but is surfaced separately so the underlying
    /// parser is identifiable in logs and panics
    #[error("simd-json deserialization error: {0}")]
    SimdJson(String),

    /// Represents errors from the Solana SDK for signing operations
    ///
    /// This captures errors from the signing operations in the Solana SDK
    #[error("Signer error: {0}")]
    SignerError(#[from] SignerError),

    /// Indicates that the transaction confirmation timed out
    ///
    /// For polling a transaction's confirmation status
    #[error("Transaction confirmation timed out with error code {code}: {text}")]
    Timeout { code: StatusCode, text: String },

    /// Represents transaction errors from the Solana SDK
    ///
    /// This captures errors that occur when processing transactions
    #[error("Transaction error: {0}")]
    TransactionError(#[from] TransactionError),

    /// Indicates the request lacked valid authentication credentials
    ///
    /// This error is returned in response to a missing, invalid, or expired API key
    #[error("Unauthorized access to {path}: {text}")]
    Unauthorized { path: String, text: String },

    /// A fallback error used when an unexpected or uncategorized issue occurs
    ///
    /// This error includes the HTTP status code and message to help with debugging, acting as a generic catch-all for all other errors
    #[error("Unknown error has occurred: HTTP {code} - {text}")]
    Unknown { code: StatusCode, text: String },

    /// Indicates a failure in the underlying WebSocket (tungstenite) connection
    ///
    /// This captures connection errors, protocol violations, and other WebSocket-level failures
    #[error("Unable to connect to server: {0}")]
    Tungstenite(#[from] tokio_tungstenite::tungstenite::Error),

    /// Indicates the WebSocket connection was closed unexpectedly
    ///
    /// Includes a message describing the close reason or frame
    #[error("Websocket connection closed ({0})")]
    WebsocketClosed(String),

    /// Represents errors specific to the Helius enhanced (Geyser) WebSocket
    ///
    /// Returned for subscription failures, unsupported cluster configurations, or server-side errors
    #[error("Enhanced websocket: {message}: {reason}")]
    EnhancedWebsocket { reason: String, message: String },

    /// Indicates a failure to parse a URL
    ///
    /// Returned when a provided RPC or WebSocket URL is malformed
    #[error("URL parse error: {0}")]
    UrlParseError(#[from] url::ParseError),

    /// Indicates a TLS/SSL handshake or configuration error
    ///
    /// Returned when the HTTP client fails to establish a secure connection
    #[error("TLS error: {0}")]
    TlsError(String),
}

impl HeliusError {
    /// Converts a `StatusCode` and message into the appropriate `HeliusError`
    ///
    /// This utility function helps map HTTP status codes to the more specific errors detailed in this enum
    pub fn from_response_status(status: StatusCode, path: String, text: String) -> Self {
        match status {
            StatusCode::BAD_REQUEST => HeliusError::BadRequest { path, text },
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => HeliusError::Unauthorized { path, text },
            StatusCode::NOT_FOUND => HeliusError::NotFound { text },
            StatusCode::INTERNAL_SERVER_ERROR => HeliusError::InternalError { code: status, text },
            StatusCode::TOO_MANY_REQUESTS => HeliusError::RateLimitExceeded { path },
            _ => HeliusError::Unknown { code: status, text },
        }
    }

    /// Returns the underlying [`reqwest::Error`], if this error came from the HTTP client
    ///
    /// Covers [`HeliusError::Network`] and [`HeliusError::ReqwestError`]. Use this to inspect the
    /// failure with `reqwest`'s own predicates (`is_decode`, `is_body`, `is_redirect`, `status`,
    /// ...) without downcasting through [`std::error::Error::source`]
    pub fn as_reqwest(&self) -> Option<&ReqwestError> {
        match self {
            HeliusError::Network(err) | HeliusError::ReqwestError(err) => Some(err),
            _ => None,
        }
    }

    /// Returns `true` if this error was caused by an HTTP request timing out
    ///
    /// This reports *transport* timeouts only. Confirmation polling that runs out of time is
    /// reported as [`HeliusError::Timeout`], which is a distinct condition — match on it directly
    pub fn is_timeout(&self) -> bool {
        self.as_reqwest().is_some_and(ReqwestError::is_timeout)
    }

    /// Returns `true` if this error was caused by a failure to reach the server
    ///
    /// Connection refused, DNS resolution failure, and TLS handshake failure all land here. Such a
    /// request never arrived, so retrying it is safe regardless of whether the operation is
    /// idempotent
    pub fn is_connect(&self) -> bool {
        self.as_reqwest().is_some_and(ReqwestError::is_connect)
    }
}

impl From<SerdeJsonError> for HeliusError {
    /// Converts a `SerdeJsonError` into a `HeliusError`
    ///
    /// This allows for the seamless integration of JSON parsing errors into the broader error handling system
    fn from(err: SerdeJsonError) -> HeliusError {
        HeliusError::SerdeJson(err)
    }
}

impl From<simd_json::Error> for HeliusError {
    fn from(err: simd_json::Error) -> HeliusError {
        HeliusError::SimdJson(err.to_string())
    }
}

impl From<tokio::task::JoinError> for HeliusError {
    /// Converts a `tokio::task::JoinError` into [`HeliusError::Unknown`]
    ///
    /// A `JoinError` means a task handed to `tokio::task::spawn_blocking` did not complete, either
    /// because it panicked or because the runtime is shutting down. It carries no HTTP status, so
    /// it is reported as an internal error. This lets the result of a `spawn_blocking` decode
    /// (see `request_handler::decode_response`) be unwrapped with `??` inside a function
    /// returning the SDK's [`Result`]
    fn from(err: tokio::task::JoinError) -> Self {
        HeliusError::Unknown {
            code: StatusCode::INTERNAL_SERVER_ERROR,
            text: format!("Blocking task failed to complete: {err}"),
        }
    }
}

impl From<SanitizeError> for HeliusError {
    /// Converts a Solana `SanitizeError` into [`HeliusError::InvalidInput`]
    fn from(err: SanitizeError) -> Self {
        HeliusError::InvalidInput(err.to_string())
    }
}

impl From<ReqwestError> for HeliusError {
    /// Converts a `reqwest::Error` into the appropriate `HeliusError` variant
    ///
    /// Builder errors (typically TLS configuration issues) are mapped to [`HeliusError::TlsError`],
    /// while all other request errors are mapped to [`HeliusError::ReqwestError`]
    fn from(err: reqwest::Error) -> Self {
        if err.is_builder() {
            HeliusError::TlsError(err.to_string())
        } else {
            HeliusError::ReqwestError(err)
        }
    }
}

/// A handy type alias for handling results across the Helius SDK
pub type Result<T> = std::result::Result<T, HeliusError>;
