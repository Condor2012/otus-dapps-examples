use near_sdk::{AccountId, PanicOnDefault, env, near, store::LookupMap};

pub const MAX_STATUS_LEN: usize = 140;

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct StatusContract {
    statuses: LookupMap<AccountId, String>,
}

#[near]
impl StatusContract {
    #[init]
    pub fn new() -> Self {
        Self {
            statuses: LookupMap::new(b"s"),
        }
    }

    pub fn set_status(&mut self, message: String) {
        assert!(
            !message.trim().is_empty() && message.len() <= MAX_STATUS_LEN,
            "status must contain 1 to {MAX_STATUS_LEN} UTF-8 bytes"
        );
        let author = env::predecessor_account_id();
        self.statuses.insert(author.clone(), message.clone());
        env::log_str(&format!("status updated for {author}"));
    }

    pub fn get_status(&self, account_id: AccountId) -> Option<String> {
        self.statuses.get(&account_id).cloned()
    }

    pub fn delete_status(&mut self) -> bool {
        let author = env::predecessor_account_id();
        self.statuses.remove(&author).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::VMContextBuilder;
    use near_sdk::testing_env;

    fn account(name: &str) -> AccountId {
        name.parse().unwrap()
    }

    fn set_predecessor(account_id: AccountId) {
        let context = VMContextBuilder::new()
            .predecessor_account_id(account_id)
            .build();
        testing_env!(context);
    }

    #[test]
    fn statuses_are_isolated_by_predecessor() {
        let alice = account("alice.testnet");
        let bob = account("bob.testnet");
        let mut contract = StatusContract::new();

        set_predecessor(alice.clone());
        contract.set_status("learning NEAR".into());
        set_predecessor(bob.clone());
        contract.set_status("testing WASM".into());

        assert_eq!(contract.get_status(alice).as_deref(), Some("learning NEAR"));
        assert_eq!(contract.get_status(bob).as_deref(), Some("testing WASM"));
        assert_eq!(contract.get_status(account("carol.testnet")), None);
    }

    #[test]
    fn user_deletes_only_own_status() {
        let alice = account("alice.testnet");
        let bob = account("bob.testnet");
        let mut contract = StatusContract::new();

        set_predecessor(alice.clone());
        contract.set_status("alice status".into());
        set_predecessor(bob.clone());
        assert!(!contract.delete_status());
        assert!(contract.get_status(alice.clone()).is_some());

        set_predecessor(alice.clone());
        assert!(contract.delete_status());
        assert_eq!(contract.get_status(alice), None);
        assert!(!contract.delete_status());
    }

    #[test]
    #[should_panic(expected = "status must contain")]
    fn rejects_empty_status() {
        set_predecessor(account("alice.testnet"));
        StatusContract::new().set_status("   ".into());
    }

    #[test]
    #[should_panic(expected = "status must contain")]
    fn rejects_overlong_status() {
        set_predecessor(account("alice.testnet"));
        StatusContract::new().set_status("x".repeat(MAX_STATUS_LEN + 1));
    }
}
