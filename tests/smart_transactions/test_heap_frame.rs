use std::sync::{Arc, Mutex};

use helius::error::HeliusError;
use helius::optimized_transaction::build_v1_transaction;
use helius::types::*;
use helius::Helius;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use mockito::{Matcher, Server};
use solana_compute_budget_interface::ComputeBudgetInstruction;
use solana_message::VersionedMessage;
use solana_sdk::{
    hash::Hash,
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{keypair_from_seed, Signer},
};
use solana_system_interface::instruction as system_instruction;
use solana_transaction::versioned::VersionedTransaction;

use super::helpers::{mock_latest_blockhash, mock_priority_fee_estimate, setup_mock};

const HEAP_SIZE: u32 = 256 * 1024;
const SEED: [u8; 32] = [7; 32];

/// The transactions sent to `simulateTransaction`, in order.
type Simulated = Arc<Mutex<Vec<VersionedTransaction>>>;

async fn setup() -> (Server, Helius, Simulated) {
    let (mut server, helius) = setup_mock().await;
    mock_latest_blockhash(&mut server);
    mock_priority_fee_estimate(&mut server);

    let simulated: Simulated = Simulated::default();
    let drafts: Simulated = Arc::clone(&simulated);
    server
        .mock("POST", Matcher::Any)
        .match_body(Matcher::Regex("simulateTransaction".to_string()))
        .with_status(200)
        .with_header("Content-Type", "application/json")
        .with_body_from_request(move |request| {
            let body: serde_json::Value = serde_json::from_slice(request.body().unwrap()).unwrap();
            let draft = STANDARD.decode(body["params"][0].as_str().unwrap()).unwrap();
            drafts.lock().unwrap().push(wincode::deserialize(&draft).unwrap());

            br#"{"jsonrpc":"2.0","result":{"context":{"slot":1},"value":{"err":null,"logs":[],"accounts":null,"unitsConsumed":50000,"returnData":null}},"id":1}"#.to_vec()
        })
        .create();

    (server, helius, simulated)
}

fn payer() -> Arc<dyn Signer> {
    Arc::new(keypair_from_seed(&SEED).unwrap())
}

fn transfer() -> Instruction {
    system_instruction::transfer(&payer().pubkey(), &Pubkey::new_unique(), 1)
}

fn heap_frame() -> Instruction {
    ComputeBudgetInstruction::request_heap_frame(HEAP_SIZE)
}

fn config(instructions: Vec<Instruction>, version: TransactionVersion) -> CreateSmartTransactionConfig {
    CreateSmartTransactionConfig {
        instructions,
        signers: vec![payer()],
        fee_payer: Some(payer()),
        version,
        ..Default::default()
    }
}

fn seed_config(instructions: Vec<Instruction>, version: TransactionVersion) -> CreateSmartTransactionSeedConfig {
    let mut config = CreateSmartTransactionSeedConfig::new(instructions, vec![SEED]);
    config.version = version;
    config
}

/// The heap size in the message header config (v1 only), and how many heap frame instructions the
/// message carries.
fn heap_of(message: &VersionedMessage) -> (Option<u32>, usize) {
    let header: Option<u32> = match message {
        VersionedMessage::V1(message) => message.config.heap_size,
        _ => None,
    };
    let instructions: usize = message
        .instructions()
        .iter()
        .filter(|instruction| instruction.data == heap_frame().data)
        .count();

    (header, instructions)
}

fn message_of(transaction: SmartTransaction) -> VersionedMessage {
    match transaction {
        SmartTransaction::Legacy(transaction) => VersionedMessage::Legacy(transaction.message),
        SmartTransaction::Versioned(transaction) => transaction.message,
    }
}

fn assert_duplicate_error<T>(result: Result<T, HeliusError>) {
    match result.err() {
        Some(HeliusError::InvalidInput(message)) => {
            assert!(message.contains("Duplicate RequestHeapFrame"), "{message}")
        }
        other => panic!("expected a duplicate heap frame error, got {other:?}"),
    }
}

/// Every builder keeps a requested heap frame as an instruction on legacy and v0, in the simulated
/// draft as well as in the transaction it returns.
#[tokio::test(flavor = "multi_thread")]
async fn test_heap_frame_is_kept_on_legacy_and_v0() {
    let (_server, helius, simulated) = setup().await;
    let instructions = vec![heap_frame(), transfer()];
    let legacy = config(instructions.clone(), TransactionVersion::Auto);
    let v0 = CreateSmartTransactionConfig {
        lookup_tables: Some(vec![]),
        ..config(instructions.clone(), TransactionVersion::Auto)
    };
    let seeds = seed_config(instructions, TransactionVersion::Auto);

    let built = [
        helius.create_smart_transaction(&legacy).await,
        helius.create_smart_transaction(&v0).await,
        helius.create_smart_transaction_without_signers(&legacy).await,
        helius.create_smart_transaction_with_seeds(&seeds).await,
    ];

    for result in built {
        let (transaction, _) = result.expect("a heap frame should be accepted");
        assert_eq!(heap_of(&message_of(transaction)), (None, 1));
    }

    let simulated = simulated.lock().unwrap();
    assert_eq!(simulated.len(), 4);
    assert!(simulated.iter().all(|draft| heap_of(&draft.message) == (None, 1)));
}

/// On v1 a compute-budget instruction is a no-op, so the size has to move to the header config, in
/// the simulated draft as well as in the transaction.
#[tokio::test(flavor = "multi_thread")]
async fn test_heap_frame_moves_to_the_header_on_v1() {
    let (_server, helius, simulated) = setup().await;
    let instructions = vec![heap_frame(), transfer()];

    let built = [
        helius
            .create_smart_transaction(&config(instructions.clone(), TransactionVersion::V1))
            .await,
        helius
            .create_smart_transaction_with_seeds(&seed_config(instructions, TransactionVersion::V1))
            .await,
    ];

    for result in built {
        let (transaction, _) = result.expect("a heap frame should be accepted");
        let message = message_of(transaction);
        assert_eq!(heap_of(&message), (Some(HEAP_SIZE), 0));
        assert_eq!(
            message.instructions().len(),
            1,
            "the transfer should be the only instruction"
        );
    }

    let simulated = simulated.lock().unwrap();
    assert_eq!(simulated.len(), 2);
    assert!(simulated
        .iter()
        .all(|draft| heap_of(&draft.message) == (Some(HEAP_SIZE), 0)));
}

/// Without a heap frame the v1 header leaves the heap size unset, so the default heap applies.
#[test]
fn test_v1_header_has_no_heap_size_by_default() {
    let payer = keypair_from_seed(&SEED).unwrap();
    let transaction = build_v1_transaction(
        &payer.pubkey(),
        &[transfer()],
        &[&payer],
        Hash::new_unique(),
        None,
        None,
        None,
    )
    .unwrap();

    assert_eq!(heap_of(&transaction.message), (None, 0));
}

/// The runtime refuses a second heap frame, even for the same size, so every builder does too.
#[tokio::test(flavor = "multi_thread")]
async fn test_duplicate_heap_frames_are_rejected() {
    let (_server, helius, simulated) = setup().await;
    let instructions = vec![heap_frame(), heap_frame(), transfer()];

    for version in [TransactionVersion::Auto, TransactionVersion::V1] {
        assert_duplicate_error(
            helius
                .create_smart_transaction(&config(instructions.clone(), version))
                .await,
        );
        assert_duplicate_error(
            helius
                .create_smart_transaction_with_seeds(&seed_config(instructions.clone(), version))
                .await,
        );
    }
    assert_duplicate_error(
        helius
            .create_smart_transaction_without_signers(&config(instructions.clone(), TransactionVersion::Auto))
            .await,
    );

    let payer = keypair_from_seed(&SEED).unwrap();
    assert_duplicate_error(build_v1_transaction(
        &payer.pubkey(),
        &instructions,
        &[&payer],
        Hash::new_unique(),
        None,
        None,
        None,
    ));

    assert!(simulated.lock().unwrap().is_empty(), "nothing should be simulated");
}

/// A heap frame must not let the instructions the SDK replaces through.
#[tokio::test(flavor = "multi_thread")]
async fn test_heap_frame_does_not_excuse_a_compute_unit_limit() {
    let (_server, helius, _) = setup().await;
    let instructions = vec![
        heap_frame(),
        ComputeBudgetInstruction::set_compute_unit_limit(200_000),
        transfer(),
    ];

    let result = helius
        .create_smart_transaction(&config(instructions, TransactionVersion::Auto))
        .await;

    assert!(
        matches!(&result, Err(HeliusError::InvalidInput(message)) if message.contains("compute unit price")),
        "{:?}",
        result.err()
    );
}
