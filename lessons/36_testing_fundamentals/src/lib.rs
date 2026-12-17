use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    InvalidAmount,
    InsufficientFunds { available: u64, requested: u64 },
    AccountNotFound(String),
}

#[derive(Debug, Default)]
pub struct Ledger {
    balances: HashMap<String, u64>,
}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn deposit(&mut self, account: &str, cents: u64) -> Result<u64, LedgerError> {
        if cents == 0 {
            return Err(LedgerError::InvalidAmount);
        }
        let normalized = normalize_account(account);
        let entry = self.balances.entry(normalized).or_insert(0);
        *entry = entry.saturating_add(cents);
        Ok(*entry)
    }

    pub fn withdraw(&mut self, account: &str, cents: u64) -> Result<u64, LedgerError> {
        if cents == 0 {
            return Err(LedgerError::InvalidAmount);
        }
        let normalized = normalize_account(account);
        let bal = self
            .balances
            .get_mut(&normalized)
            .ok_or_else(|| LedgerError::AccountNotFound(normalized.clone()))?;
        if *bal < cents {
            return Err(LedgerError::InsufficientFunds {
                available: *bal,
                requested: cents,
            });
        }
        *bal -= cents;
        Ok(*bal)
    }

    pub fn balance(&self, account: &str) -> Option<u64> {
        self.balances.get(&normalize_account(account)).copied()
    }

    /// Panics intentionally on invariant violation to demonstrate `#[should_panic]`.
    pub fn assert_solvent(&self, min_total_cents: u64) {
        let total: u64 = self.balances.values().sum();
        assert!(
            total >= min_total_cents,
            "ledger insolvent: total={total}, required={min_total_cents}"
        );
    }
}

/// Private helper tested directly inside `#[cfg(test)] mod tests`.
fn normalize_account(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// RAII test fixture guaranteeing cleanup even if an assertion panics.
    struct TempDirFixture {
        path: PathBuf,
    }

    impl TempDirFixture {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "rustvault-test36-{label}-{}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create temp fixture dir");
            Self { path }
        }
    }

    impl Drop for TempDirFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    /// Custom assertion helper improving failure diagnostics.
    fn assert_balance_eq(ledger: &Ledger, account: &str, expected: u64) {
        let actual = ledger.balance(account);
        assert_eq!(
            actual,
            Some(expected),
            "expected balance {expected} for account '{account}', got {actual:?}"
        );
    }

    #[test]
    fn unit_tests_can_call_private_helpers() {
        assert_eq!(normalize_account("  Alice "), "alice");
    }

    #[test]
    fn test_returning_result_uses_question_mark() -> Result<(), LedgerError> {
        let mut ledger = Ledger::new();
        ledger.deposit("Alice", 500)?;
        ledger.withdraw("alice", 200)?;
        assert_balance_eq(&ledger, "ALICE", 300);
        Ok(())
    }

    #[test]
    #[should_panic(expected = "ledger insolvent")]
    fn solvency_check_panics_when_below_threshold() {
        let mut ledger = Ledger::new();
        let _ = ledger.deposit("bob", 100);
        ledger.assert_solvent(1_000);
    }

    #[test]
    fn raii_fixture_cleans_up_automatically() {
        let dir_path = {
            let fixture = TempDirFixture::new("ledger");
            let file = fixture.path.join("snapshot.txt");
            fs::write(&file, "alice=500").expect("write fixture file");
            assert!(file.exists());
            fixture.path.clone()
        };
        assert!(!dir_path.exists(), "fixture Drop must delete temp directory");
    }

    #[test]
    #[ignore = "slow stress test; run with `cargo test -p testing_fundamentals -- --ignored`"]
    fn slow_batch_stress_test() {
        let mut ledger = Ledger::new();
        for i in 1..=10_000_u64 {
            let _ = ledger.deposit("stress", i);
        }
        assert_eq!(ledger.balance("stress"), Some(50_005_000));
    }
}
