use {
    anchor_lang::{
        InstructionData, ToAccountMetas,
        solana_program::{instruction::Instruction, system_program},
    },
    counter_program::{accounts, instruction},
    solana_commitment_config::CommitmentConfig,
    solana_keypair::{Keypair, read_keypair_file},
    solana_message::{Message, VersionedMessage},
    solana_rpc_client::nonblocking::rpc_client::RpcClient,
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    std::{env, path::PathBuf},
};

fn keypair_from_env(name: &str, default: &str) -> Keypair {
    let path = env::var(name)
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env::var("HOME").unwrap()).join(default));
    read_keypair_file(path).unwrap()
}

async fn send(
    rpc: &RpcClient,
    payer: &Keypair,
    instruction: Instruction,
    signers: &[&Keypair],
) -> Result<(), Box<dyn std::error::Error>> {
    let blockhash = rpc.get_latest_blockhash().await?;
    let message = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let transaction = VersionedTransaction::try_new(VersionedMessage::Legacy(message), signers)?;
    let signature = rpc.send_and_confirm_transaction(&transaction).await?;
    println!("https://explorer.solana.com/tx/{signature}?cluster=devnet");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command = env::args().nth(1).expect("initialize или increment");
    let payer = keypair_from_env("SOLANA_KEYPAIR", ".config/solana/id.json");
    let rpc = RpcClient::new_with_commitment(
        env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "https://api.devnet.solana.com".into()),
        CommitmentConfig::confirmed(),
    );

    match command.as_str() {
        "initialize" => {
            let counter = keypair_from_env("COUNTER_KEYPAIR", ".config/solana/counter.json");
            let initialize = Instruction::new_with_bytes(
                counter_program::id(),
                &instruction::Initialize {}.data(),
                accounts::Initialize {
                    payer: payer.pubkey(),
                    counter: counter.pubkey(),
                    system_program: system_program::ID,
                }
                .to_account_metas(None),
            );
            send(&rpc, &payer, initialize, &[&payer, &counter]).await?;
            println!("counter = {}", counter.pubkey());
        }
        "increment" => {
            let counter = keypair_from_env("COUNTER_KEYPAIR", ".config/solana/counter.json");
            let increment = Instruction::new_with_bytes(
                counter_program::id(),
                &instruction::Increment {}.data(),
                accounts::Increment {
                    counter: counter.pubkey(),
                    authority: payer.pubkey(),
                }
                .to_account_metas(None),
            );
            send(&rpc, &payer, increment, &[&payer]).await?;
        }
        _ => return Err("ожидалось initialize или increment".into()),
    }
    Ok(())
}
