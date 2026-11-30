use {
    anchor_lang::{
        AccountDeserialize, InstructionData, ToAccountMetas,
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
    },
    counter_program::{Counter, accounts, instruction},
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

fn send(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: Instruction,
    signers: &[&Keypair],
) -> Result<(), String> {
    let message = Message::new_with_blockhash(
        &[instruction],
        Some(&payer.pubkey()),
        &svm.latest_blockhash(),
    );
    let transaction =
        VersionedTransaction::try_new(VersionedMessage::Legacy(message), signers).unwrap();
    svm.send_transaction(transaction)
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
}

fn read_counter(svm: &LiteSVM, address: Pubkey) -> Counter {
    let account = svm.get_account(&address).unwrap();
    let mut data: &[u8] = &account.data;
    Counter::try_deserialize(&mut data).unwrap()
}

fn initialized_counter() -> (LiteSVM, Keypair, Keypair) {
    let program_id = counter_program::id();
    let payer = Keypair::new();
    let counter = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/counter_program.so"
    ));
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 2_000_000_000).unwrap();

    let initialize = Instruction::new_with_bytes(
        program_id,
        &instruction::Initialize {}.data(),
        accounts::Initialize {
            payer: payer.pubkey(),
            counter: counter.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    send(&mut svm, &payer, initialize, &[&payer, &counter]).unwrap();
    (svm, payer, counter)
}

#[test]
fn initializes_and_increments_counter() {
    let (mut svm, payer, counter) = initialized_counter();
    let state = read_counter(&svm, counter.pubkey());
    assert_eq!(state.count, 0);
    assert_eq!(state.authority, payer.pubkey());

    let increment = Instruction::new_with_bytes(
        counter_program::id(),
        &instruction::Increment {}.data(),
        accounts::Increment {
            counter: counter.pubkey(),
            authority: payer.pubkey(),
        }
        .to_account_metas(None),
    );
    send(&mut svm, &payer, increment, &[&payer]).unwrap();
    assert_eq!(read_counter(&svm, counter.pubkey()).count, 1);
}

#[test]
fn rejects_wrong_authority_without_changing_state() {
    let (mut svm, payer, counter) = initialized_counter();
    let stranger = Keypair::new();
    svm.airdrop(&stranger.pubkey(), 1_000_000_000).unwrap();

    let increment = Instruction::new_with_bytes(
        counter_program::id(),
        &instruction::Increment {}.data(),
        accounts::Increment {
            counter: counter.pubkey(),
            authority: stranger.pubkey(),
        }
        .to_account_metas(None),
    );
    let error = send(&mut svm, &stranger, increment, &[&stranger]).unwrap_err();
    assert!(error.contains("ConstraintHasOne"), "{error}");
    assert_eq!(read_counter(&svm, counter.pubkey()).count, 0);
    assert_eq!(
        read_counter(&svm, counter.pubkey()).authority,
        payer.pubkey()
    );
}
