use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

/// Checks whether a given string slice is a valid Solana address.
///
/// A valid Solana address is a base58-encoded 32-byte public key that
/// successfully parses as a [`Pubkey`]. The length pre-check (32–44
/// characters) is a cheap early reject; the authoritative check is
/// `Pubkey::from_str`.
///
/// This helper does **not** trim whitespace. Callers that receive
/// user input should typically call `.trim()` first (see
/// `validate_rebate_address` in `config` for an example).
///
/// # Arguments
/// * `address` - A string slice representing an address to validate
///
/// # Returns
/// `true` if `address` is a valid Solana public key, `false` otherwise
pub fn is_valid_solana_address(address: &str) -> bool {
    address.len() >= 32 && address.len() <= 44 && Pubkey::from_str(address).is_ok()
}
