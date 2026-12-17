use testing_fundamentals::{Ledger, LedgerError};

#[test]
fn integration_public_api_deposit_and_withdraw() {
    let mut ledger = Ledger::new();
    assert_eq!(ledger.deposit("acme", 1000), Ok(1000));
    assert_eq!(
        ledger.withdraw("acme", 1500),
        Err(LedgerError::InsufficientFunds {
            available: 1000,
            requested: 1500,
        })
    );
    assert_eq!(ledger.withdraw("acme", 250), Ok(750));
}

#[test]
fn integration_rejects_zero_amounts_and_unknown_accounts() {
    let mut ledger = Ledger::new();
    assert_eq!(ledger.deposit("x", 0), Err(LedgerError::InvalidAmount));
    assert_eq!(
        ledger.withdraw("missing", 10),
        Err(LedgerError::AccountNotFound("missing".into()))
    );
}
