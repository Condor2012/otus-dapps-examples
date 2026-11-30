use {
    anchor_lang::{
        InstructionData, ToAccountMetas,
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
    },
    pda_message_board::{accounts, instruction},
    solana_commitment_config::CommitmentConfig,
    solana_keypair::{Keypair, read_keypair_file},
    solana_message::{Message, VersionedMessage},
    solana_rpc_client::nonblocking::rpc_client::RpcClient,
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    std::{env, path::PathBuf, str::FromStr},
};

async fn send(
    rpc: &RpcClient,
    payer: &Keypair,
    instruction: Instruction,
) -> Result<(), Box<dyn std::error::Error>> {
    let blockhash = rpc.get_latest_blockhash().await?;
    let message = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let transaction = VersionedTransaction::try_new(VersionedMessage::Legacy(message), &[payer])?;
    let signature = rpc.send_and_confirm_transaction(&transaction).await?;
    println!("https://explorer.solana.com/tx/{signature}?cluster=devnet");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command = env::args().nth(1).expect("create, edit, tip или close");
    let payer = read_keypair_file(
        env::var("SOLANA_KEYPAIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                PathBuf::from(env::var("HOME").unwrap()).join(".config/solana/id.json")
            }),
    )?;
    let rpc = RpcClient::new_with_commitment(
        env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "https://api.devnet.solana.com".into()),
        CommitmentConfig::confirmed(),
    );
    let author = match env::var("AUTHOR_PUBKEY") {
        Ok(key) => Pubkey::from_str(&key)?,
        Err(_) => payer.pubkey(),
    };
    let message_id = env::var("MESSAGE_ID")
        .unwrap_or_else(|_| "7".into())
        .parse::<u64>()?;
    let (message, _) = Pubkey::find_program_address(
        &[b"message", author.as_ref(), &message_id.to_le_bytes()],
        &pda_message_board::id(),
    );
    println!("message PDA = {message}");

    let instruction = match command.as_str() {
        "create" => Instruction::new_with_bytes(
            pda_message_board::id(),
            &instruction::CreateMessage {
                message_id,
                text: env::var("TEXT").unwrap_or_else(|_| "hello devnet".into()),
            }
            .data(),
            accounts::CreateMessage {
                author: payer.pubkey(),
                message,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        ),
        "edit" => Instruction::new_with_bytes(
            pda_message_board::id(),
            &instruction::EditMessage {
                text: env::var("TEXT").expect("TEXT обязателен"),
            }
            .data(),
            accounts::EditMessage {
                author: payer.pubkey(),
                message,
            }
            .to_account_metas(None),
        ),
        "tip" => Instruction::new_with_bytes(
            pda_message_board::id(),
            &instruction::Tip {
                amount: env::var("LAMPORTS")
                    .unwrap_or_else(|_| "1000".into())
                    .parse()?,
            }
            .data(),
            accounts::Tip {
                message,
                tipper: payer.pubkey(),
                recipient: author,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        ),
        "close" => Instruction::new_with_bytes(
            pda_message_board::id(),
            &instruction::CloseMessage {}.data(),
            accounts::CloseMessage {
                author: payer.pubkey(),
                message,
            }
            .to_account_metas(None),
        ),
        _ => return Err("ожидалось create, edit, tip или close".into()),
    };
    send(&rpc, &payer, instruction).await
}
