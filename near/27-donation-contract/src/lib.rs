use near_sdk::{
    AccountId, NearToken, PanicOnDefault, Promise, env,
    json_types::{U64, U128},
    near,
    store::IterableMap,
};

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct DonationContract {
    beneficiary: AccountId,
    donations: IterableMap<AccountId, NearToken>,
}

#[near(serializers = [json])]
pub struct Donation {
    pub account_id: AccountId,
    pub total_amount: U128,
}

#[near]
impl DonationContract {
    #[init]
    pub fn new(beneficiary: AccountId) -> Self {
        Self {
            beneficiary,
            donations: IterableMap::new(b"d"),
        }
    }

    #[payable]
    pub fn donate(&mut self) -> Promise {
        let donor = env::predecessor_account_id();
        let amount = env::attached_deposit();
        assert!(amount.as_yoctonear() > 0, "donation must be positive");

        let previous = self.donations.get(&donor).copied().unwrap_or_default();
        let total = previous
            .checked_add(amount)
            .expect("donation total overflow");
        self.donations.insert(donor.clone(), total);
        env::log_str(&format!("{donor} donated {amount}"));

        Promise::new(self.beneficiary.clone()).transfer(amount)
    }

    pub fn beneficiary(&self) -> AccountId {
        self.beneficiary.clone()
    }

    pub fn get_donation_for_account(&self, account_id: AccountId) -> Donation {
        let total = self.donations.get(&account_id).copied().unwrap_or_default();
        Donation {
            account_id,
            total_amount: U128(total.as_yoctonear()),
        }
    }

    pub fn number_of_donors(&self) -> U64 {
        U64(self.donations.len() as u64)
    }

    pub fn get_donations(&self, from_index: Option<u32>, limit: Option<u32>) -> Vec<Donation> {
        self.donations
            .iter()
            .skip(from_index.unwrap_or(0) as usize)
            .take(limit.unwrap_or(20).min(50) as usize)
            .map(|(account_id, amount)| Donation {
                account_id: account_id.clone(),
                total_amount: U128(amount.as_yoctonear()),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::VMContextBuilder;
    use near_sdk::testing_env;

    const ONE_NEAR: NearToken = NearToken::from_near(1);

    fn account(name: &str) -> AccountId {
        name.parse().unwrap()
    }

    fn set_donor(donor: AccountId, amount: NearToken) {
        testing_env!(
            VMContextBuilder::new()
                .predecessor_account_id(donor)
                .attached_deposit(amount)
                .build()
        );
    }

    #[test]
    fn accumulates_donations_per_account() {
        let alice = account("alice.testnet");
        let bob = account("bob.testnet");
        let mut contract = DonationContract::new(account("beneficiary.testnet"));

        set_donor(alice.clone(), ONE_NEAR);
        let _ = contract.donate();
        set_donor(bob.clone(), ONE_NEAR);
        let _ = contract.donate();
        set_donor(alice.clone(), NearToken::from_near(3));
        let _ = contract.donate();

        assert_eq!(contract.number_of_donors(), U64(2));
        assert_eq!(
            contract.get_donation_for_account(alice).total_amount,
            U128(NearToken::from_near(4).as_yoctonear())
        );
        assert_eq!(
            contract.get_donation_for_account(bob).total_amount,
            U128(ONE_NEAR.as_yoctonear())
        );
    }

    #[test]
    fn pagination_limits_results() {
        let mut contract = DonationContract::new(account("beneficiary.testnet"));
        for name in ["alice.testnet", "bob.testnet"] {
            set_donor(account(name), ONE_NEAR);
            let _ = contract.donate();
        }
        let donations = contract.get_donations(Some(1), Some(1));
        assert_eq!(donations.len(), 1);
        assert_eq!(donations[0].account_id, account("bob.testnet"));
    }

    #[test]
    #[should_panic(expected = "donation must be positive")]
    fn rejects_zero_deposit() {
        set_donor(account("alice.testnet"), NearToken::from_yoctonear(0));
        let _ = DonationContract::new(account("beneficiary.testnet")).donate();
    }
}
