#[cfg(test)]
mod tests {
    use super::*;

    const A: AccountId = AccountId(1);
    const B: AccountId = AccountId(2);
    const NOBODY: AccountId = AccountId(99);

    fn with_two_accounts() -> Ledger {
        let mut ledger = Ledger::new();
        ledger.execute(Command::Open(A)).unwrap();
        ledger.execute(Command::Open(B)).unwrap();
        ledger.execute(Command::Deposit(A, Cents(100))).unwrap();
        ledger
    }

    #[test]
    fn opens_and_deposits() {
        let mut ledger = Ledger::new();
        ledger.execute(Command::Open(A)).unwrap();
        ledger.execute(Command::Deposit(A, Cents(500))).unwrap();
        ledger.execute(Command::Withdraw(A, Cents(200))).unwrap();
        assert_eq!(ledger.balance(A), Some(Cents(300)));
        assert_eq!(ledger.history().len(), 3);
        assert_eq!(ledger.history()[1], Command::Deposit(A, Cents(500)));
    }

    #[test]
    fn validates_accounts_and_amounts() {
        let mut ledger = with_two_accounts();
        assert_eq!(ledger.execute(Command::Open(A)), Err(LedgerError::AlreadyExists(A)));
        assert_eq!(ledger.execute(Command::Deposit(NOBODY, Cents(5))), Err(LedgerError::UnknownAccount(NOBODY)));
        assert_eq!(ledger.execute(Command::Withdraw(NOBODY, Cents(5))), Err(LedgerError::UnknownAccount(NOBODY)));
        assert_eq!(ledger.execute(Command::Deposit(A, Cents(0))), Err(LedgerError::ZeroAmount));
        assert_eq!(ledger.execute(Command::Withdraw(A, Cents(0))), Err(LedgerError::ZeroAmount));
        assert_eq!(ledger.history().len(), 3);
    }

    #[test]
    fn refuses_overdraft() {
        let mut ledger = Ledger::new();
        ledger.execute(Command::Open(A)).unwrap();
        ledger.execute(Command::Deposit(A, Cents(30))).unwrap();
        assert_eq!(
            ledger.execute(Command::Withdraw(A, Cents(50))),
            Err(LedgerError::Insufficient { account: A, balance: Cents(30), needed: Cents(50) })
        );
        assert_eq!(ledger.balance(A), Some(Cents(30)));
    }

    #[test]
    fn transfers_atomically() {
        let mut ledger = with_two_accounts();
        ledger.execute(Command::Transfer { from: A, to: B, amount: Cents(40) }).unwrap();
        assert_eq!((ledger.balance(A), ledger.balance(B)), (Some(Cents(60)), Some(Cents(40))));
        assert_eq!(ledger.total(), Cents(100));

        let history = ledger.history().len();
        assert_eq!(
            ledger.execute(Command::Transfer { from: A, to: B, amount: Cents(61) }),
            Err(LedgerError::Insufficient { account: A, balance: Cents(60), needed: Cents(61) })
        );
        assert_eq!(
            ledger.execute(Command::Transfer { from: A, to: NOBODY, amount: Cents(10) }),
            Err(LedgerError::UnknownAccount(NOBODY))
        );
        assert_eq!(ledger.execute(Command::Transfer { from: A, to: A, amount: Cents(10) }), Err(LedgerError::SameAccount));
        assert_eq!((ledger.balance(A), ledger.balance(B)), (Some(Cents(60)), Some(Cents(40))));
        assert_eq!(ledger.history().len(), history);
    }

    #[test]
    fn closes_empty_accounts() {
        let mut ledger = with_two_accounts();
        assert_eq!(ledger.execute(Command::Close(A)), Err(LedgerError::NotEmpty(A)));
        ledger.execute(Command::Close(B)).unwrap();
        assert_eq!(ledger.balance(B), None);
        assert_eq!(ledger.execute(Command::Deposit(B, Cents(1))), Err(LedgerError::UnknownAccount(B)));
        assert_eq!(ledger.execute(Command::Close(NOBODY)), Err(LedgerError::UnknownAccount(NOBODY)));
    }

    #[test]
    fn replays_history() {
        let mut ledger = with_two_accounts();
        ledger.execute(Command::Transfer { from: A, to: B, amount: Cents(25) }).unwrap();
        let copy = Ledger::replay(ledger.history()).unwrap();
        assert_eq!(copy.balance(A), Some(Cents(75)));
        assert_eq!(copy.balance(B), Some(Cents(25)));
        assert_eq!(copy.history(), ledger.history());

        let bad = [Command::Open(A), Command::Withdraw(A, Cents(1))];
        assert_eq!(
            Ledger::replay(&bad).unwrap_err(),
            (1, LedgerError::Insufficient { account: A, balance: Cents(0), needed: Cents(1) })
        );
    }
}
