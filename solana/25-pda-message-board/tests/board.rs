use {
    anchor_lang::{
        AccountDeserialize, InstructionData, ToAccountMetas,
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
    },
    litesvm::LiteSVM,
    pda_message_board::{Message as BoardMessage, accounts, instruction},
    solana_keypair::Keypair,
    solana_message::{Message as TransactionMessage, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const MESSAGE_ID: u64 = 7;

fn send(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: Instruction,
    signers: &[&Keypair],
) -> Result<(), String> {
    let message = TransactionMessage::new_with_blockhash(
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

fn message_address(author: Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"message", author.as_ref(), &MESSAGE_ID.to_le_bytes()],
        &pda_message_board::id(),
    )
}

fn read_message(svm: &LiteSVM, address: Pubkey) -> BoardMessage {
    let account = svm.get_account(&address).unwrap();
    let mut data: &[u8] = &account.data;
    BoardMessage::try_deserialize(&mut data).unwrap()
}

fn fixture() -> (LiteSVM, Keypair, Pubkey, u8) {
    let author = Keypair::new();
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/pda_message_board.so"
    ));
    svm.add_program(pda_message_board::id(), bytes).unwrap();
    svm.airdrop(&author.pubkey(), 2_000_000_000).unwrap();
    let (message, bump) = message_address(author.pubkey());
    (svm, author, message, bump)
}

fn create(
    svm: &mut LiteSVM,
    author: &Keypair,
    message: Pubkey,
    message_id: u64,
    text: &str,
) -> Result<(), String> {
    let create = Instruction::new_with_bytes(
        pda_message_board::id(),
        &instruction::CreateMessage {
            message_id,
            text: text.into(),
        }
        .data(),
        accounts::CreateMessage {
            author: author.pubkey(),
            message,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    send(svm, author, create, &[author])
}

#[test]
fn creates_edits_tips_and_closes_message() {
    let (mut svm, author, message, bump) = fixture();
    create(&mut svm, &author, message, MESSAGE_ID, "hello").unwrap();
    let state = read_message(&svm, message);
    assert_eq!(state.author, author.pubkey());
    assert_eq!(state.bump, bump);
    assert_eq!(state.tips, 0);

    let edit = Instruction::new_with_bytes(
        pda_message_board::id(),
        &instruction::EditMessage {
            text: "updated".into(),
        }
        .data(),
        accounts::EditMessage {
            author: author.pubkey(),
            message,
        }
        .to_account_metas(None),
    );
    send(&mut svm, &author, edit, &[&author]).unwrap();
    assert_eq!(read_message(&svm, message).text, "updated");

    let tipper = Keypair::new();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();
    let author_before = svm.get_balance(&author.pubkey()).unwrap();
    let tip = Instruction::new_with_bytes(
        pda_message_board::id(),
        &instruction::Tip { amount: 250_000 }.data(),
        accounts::Tip {
            message,
            tipper: tipper.pubkey(),
            recipient: author.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    send(&mut svm, &tipper, tip, &[&tipper]).unwrap();
    assert_eq!(read_message(&svm, message).tips, 250_000);
    assert_eq!(
        svm.get_balance(&author.pubkey()).unwrap(),
        author_before + 250_000
    );

    let close = Instruction::new_with_bytes(
        pda_message_board::id(),
        &instruction::CloseMessage {}.data(),
        accounts::CloseMessage {
            author: author.pubkey(),
            message,
        }
        .to_account_metas(None),
    );
    send(&mut svm, &author, close, &[&author]).unwrap();
    assert!(svm.get_account(&message).is_none());
}

#[test]
fn rejects_wrong_author_and_invalid_text() {
    let (mut svm, author, message, _) = fixture();
    create(&mut svm, &author, message, MESSAGE_ID, "hello").unwrap();
    let stranger = Keypair::new();
    svm.airdrop(&stranger.pubkey(), 1_000_000_000).unwrap();
    let edit = Instruction::new_with_bytes(
        pda_message_board::id(),
        &instruction::EditMessage {
            text: "stolen".into(),
        }
        .data(),
        accounts::EditMessage {
            author: stranger.pubkey(),
            message,
        }
        .to_account_metas(None),
    );
    let error = send(&mut svm, &stranger, edit, &[&stranger]).unwrap_err();
    assert!(
        error.contains("ConstraintSeeds") || error.contains("ConstraintHasOne"),
        "{error}"
    );
    assert_eq!(read_message(&svm, message).text, "hello");

    let error = create(
        &mut svm,
        &author,
        Pubkey::find_program_address(
            &[b"message", author.pubkey().as_ref(), &8_u64.to_le_bytes()],
            &pda_message_board::id(),
        )
        .0,
        8,
        "   ",
    )
    .unwrap_err();
    assert!(error.contains("InvalidText"), "{error}");
}

#[test]
fn rejects_wrong_tip_recipient_without_transfer() {
    let (mut svm, author, message, _) = fixture();
    create(&mut svm, &author, message, MESSAGE_ID, "hello").unwrap();
    let tipper = Keypair::new();
    let stranger = Keypair::new();
    svm.airdrop(&tipper.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&stranger.pubkey(), 1_000_000_000).unwrap();
    let stranger_before = svm.get_balance(&stranger.pubkey()).unwrap();
    let tip = Instruction::new_with_bytes(
        pda_message_board::id(),
        &instruction::Tip { amount: 100 }.data(),
        accounts::Tip {
            message,
            tipper: tipper.pubkey(),
            recipient: stranger.pubkey(),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    let error = send(&mut svm, &tipper, tip, &[&tipper]).unwrap_err();
    assert!(error.contains("WrongRecipient"), "{error}");
    assert_eq!(read_message(&svm, message).tips, 0);
    assert_eq!(
        svm.get_balance(&stranger.pubkey()).unwrap(),
        stranger_before
    );
}
