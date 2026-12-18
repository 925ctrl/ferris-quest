use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountId(pub u32);

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Open(AccountId),
    Deposit(AccountId, Cents),
    Withdraw(AccountId, Cents),
    Transfer { from: AccountId, to: AccountId, amount: Cents },
    Close(AccountId),
}

#[derive(Debug, PartialEq)]
pub enum LedgerError {
    UnknownAccount(AccountId),
    AlreadyExists(AccountId),
    Insufficient { account: AccountId, balance: Cents, needed: Cents },
    NotEmpty(AccountId),
    SameAccount,
    ZeroAmount,
}

#[derive(Debug, Default)]
pub struct Ledger {
    accounts: BTreeMap<AccountId, Cents>,
    history: Vec<Command>,
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger::default()
    }

    pub fn balance(&self, id: AccountId) -> Option<Cents> {
        self.accounts.get(&id).copied()
    }

    pub fn total(&self) -> Cents {
        Cents(self.accounts.values().map(|c| c.0).sum())
    }

    pub fn history(&self) -> &[Command] {
        &self.history
    }

    /// Applies `command` and records it, or changes nothing and returns the error.
    pub fn execute(&mut self, command: Command) -> Result<(), LedgerError> {
        // Your code here
        todo!("apply {command:?}")
    }

    /// A ledger built by applying `commands` in order; the position and error of the first that fails.
    pub fn replay(commands: &[Command]) -> Result<Ledger, (usize, LedgerError)> {
        // Your code here
        todo!("replay {} commands", commands.len())
    }
}
