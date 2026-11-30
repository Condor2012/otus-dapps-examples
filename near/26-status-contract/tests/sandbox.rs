use near_api::{Account, NearToken};
use serde_json::json;

#[tokio::test]
async fn deployed_contract_isolates_and_deletes_statuses() -> testresult::TestResult<()> {
    let wasm_path = cargo_near_build::build_with_cli(Default::default())?;
    let wasm = std::fs::read(wasm_path)?;
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let network = near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);
    let alice = create_account(&sandbox, "alice.sandbox").await?;
    let bob = create_account(&sandbox, "bob.sandbox").await?;
    let contract = create_account(&sandbox, "status.sandbox")
        .await?
        .as_contract();
    let signer = near_api::Signer::from_secret_key(
        near_sandbox::config::DEFAULT_GENESIS_ACCOUNT_PRIVATE_KEY.parse()?,
    )?;

    near_api::Contract::deploy(contract.account_id().clone())
        .use_code(wasm)
        .with_init_call("new", json!({}))?
        .with_signer(signer.clone())
        .send_to(&network)
        .await?
        .assert_success();

    for (user, status) in [(&alice, "learning NEAR"), (&bob, "testing WASM")] {
        contract
            .call_function("set_status", json!({"message": status}))
            .transaction()
            .max_gas()
            .with_signer(user.account_id().clone(), signer.clone())
            .send_to(&network)
            .await?
            .assert_success();
    }

    let alice_status: Option<String> = contract
        .call_function("get_status", json!({"account_id": alice.account_id()}))
        .read_only()
        .fetch_from(&network)
        .await?
        .data;
    let bob_status: Option<String> = contract
        .call_function("get_status", json!({"account_id": bob.account_id()}))
        .read_only()
        .fetch_from(&network)
        .await?
        .data;
    assert_eq!(alice_status.as_deref(), Some("learning NEAR"));
    assert_eq!(bob_status.as_deref(), Some("testing WASM"));

    contract
        .call_function("delete_status", json!({}))
        .transaction()
        .max_gas()
        .with_signer(alice.account_id().clone(), signer)
        .send_to(&network)
        .await?
        .assert_success();
    let deleted: Option<String> = contract
        .call_function("get_status", json!({"account_id": alice.account_id()}))
        .read_only()
        .fetch_from(&network)
        .await?
        .data;
    assert_eq!(deleted, None);
    Ok(())
}

async fn create_account(
    sandbox: &near_sandbox::Sandbox,
    name: &str,
) -> testresult::TestResult<Account> {
    let sandbox_account_id: near_sdk::AccountId = name.parse()?;
    sandbox
        .create_account(sandbox_account_id)
        .initial_balance(NearToken::from_near(10))
        .send()
        .await?;
    Ok(Account(name.parse()?))
}
