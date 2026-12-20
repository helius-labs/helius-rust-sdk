use helius::utils::is_valid_solana_address;

#[test]
fn test_valid_addresses() {
    let valid_addresses: [&str; 6] = [
        // Real wallets / mints
        "DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263",
        "9AhKqLR67hwapvG8SA2JFXaCshXc9nALJjpKaHZrsbkw",
        // Well-known program IDs
        "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", // Token Program
        "11111111111111111111111111111111",            // System Program
        "So11111111111111111111111111111111111111112", // Native SOL (wrapped)
        "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb", // Token-2022 Program
    ];

    for addr in valid_addresses.iter() {
        assert!(
            is_valid_solana_address(addr),
            "Address {addr} should be a valid Solana address"
        );
    }
}

#[test]
fn test_invalid_addresses() {
    let invalid_addresses: [&str; 14] = [
        // Obvious garbage
        "DefinitelyNotASolanaAddress",
        "12345",
        "",
        "TooShort",
        // Length boundary failures (31 and 45 chars of valid-looking digits)
        "1234567890123456789012345678901",               // 31 chars
        "123456789012345678901234567890123456789012345", // 45 chars
        // Whitespace-only and surrounding whitespace (helper does not trim)
        "   ",
        "  DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263  ",
        "\tTokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
        // Characters outside the Solana base58 alphabet (0, O, I, l)
        "0ezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB263", // contains '0'
        "DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB26O", // contains 'O'
        "DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB26I", // contains 'I'
        "DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB26l", // contains 'l'
        // Non-base58 symbols / unicode
        "DezXAZ8z7PnrnRJjz3wXBoRgixCa6xjnB7YaB1pPB26!",
    ];

    for addr in invalid_addresses.iter() {
        assert!(
            !is_valid_solana_address(addr),
            "Address {addr:?} should not be a valid Solana address"
        );
    }
}

#[test]
fn test_length_boundaries() {
    // 32-character valid System Program is accepted
    assert!(is_valid_solana_address("11111111111111111111111111111111"));

    // One character shorter / longer than a known-good address should fail
    // (even if the characters are otherwise base58-legal)
    assert!(!is_valid_solana_address("1111111111111111111111111111111")); // 31
    assert!(!is_valid_solana_address(
        "111111111111111111111111111111111" // 33 ones — still invalid payload
    ));
}
