use near_api::{Account, AccountId, NearToken};
use near_sdk::json_types::{U64, U128};
use serde_json::json;

const ONE_NEAR: NearToken = NearToken::from_near(1);

#[tokio::test]
async fn deployed_contract_records_donations_and_transfers_funds() -> testresult::TestResult<()> {
    let wasm_path = cargo_near_build::build_with_cli(Default::default())?;
    let wasm = std::fs::read(wasm_path)?;
    let sandbox = near_sandbox::Sandbox::start_sandbox().await?;
    let network = near_api::NetworkConfig::from_rpc_url("sandbox", sandbox.rpc_addr.parse()?);
    let alice = create_account(&sandbox, "alice.sandbox").await?;
    let bob = create_account(&sandbox, "bob.sandbox").await?;
    let beneficiary = create_account(&sandbox, "beneficiary.sandbox").await?;
    let contract = create_account(&sandbox, "donation.sandbox")
        .await?
        .as_contract();
    let signer = near_api::Signer::from_secret_key(
        near_sandbox::config::DEFAULT_GENESIS_ACCOUNT_PRIVATE_KEY.parse()?,
    )?;

    near_api::Contract::deploy(contract.account_id().clone())
        .use_code(wasm)
        .with_init_call("new", json!({"beneficiary": beneficiary.account_id()}))?
        .with_signer(signer.clone())
        .send_to(&network)
        .await?
        .assert_success();

    let initial_balance = beneficiary.view().fetch_from(&network).await?.data.amount;
    for (donor, amount) in [
        (&alice, ONE_NEAR),
        (&bob, ONE_NEAR),
        (&alice, ONE_NEAR.saturating_mul(3)),
    ] {
        contract
            .call_function("donate", json!({}))
            .transaction()
            .deposit(amount)
            .max_gas()
            .with_signer(donor.account_id().clone(), signer.clone())
            .send_to(&network)
            .await?
            .assert_success();
    }

    let donors: U64 = contract
        .call_function("number_of_donors", json!({}))
        .read_only()
        .fetch_from(&network)
        .await?
        .data;
    assert_eq!(donors, U64(2));

    let alice_donation: TestDonation = contract
        .call_function(
            "get_donation_for_account",
            json!({"account_id": alice.account_id()}),
        )
        .read_only()
        .fetch_from(&network)
        .await?
        .data;
    assert_eq!(
        alice_donation.total_amount,
        U128(NearToken::from_near(4).as_yoctonear())
    );

    let donations: Vec<TestDonation> = contract
        .call_function("get_donations", json!({"from_index": 0, "limit": 50}))
        .read_only()
        .fetch_from(&network)
        .await?
        .data;
    assert_eq!(donations.len(), 2);

    let final_balance = beneficiary.view().fetch_from(&network).await?.data.amount;
    assert_eq!(
        final_balance,
        initial_balance.saturating_add(NearToken::from_near(5))
    );
    Ok(())
}

#[derive(near_sdk::serde::Deserialize)]
#[serde(crate = "near_sdk::serde")]
struct TestDonation {
    #[allow(dead_code)]
    account_id: AccountId,
    total_amount: U128,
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
