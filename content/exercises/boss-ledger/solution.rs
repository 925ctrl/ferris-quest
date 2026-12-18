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

    fn balance_of(&self, id: AccountId) -> Result<Cents, LedgerError> {
        self.balance(id).ok_or(LedgerError::UnknownAccount(id))
    }

    fn after_withdraw(&self, id: AccountId, amount: Cents) -> Result<Cents, LedgerError> {
        let balance = self.balance_of(id)?;
        balance
            .0
            .checked_sub(amount.0)
            .map(Cents)
            .ok_or(LedgerError::Insufficient { account: id, balance, needed: amount })
    }

    /// Applies `command` and records it, or changes nothing and returns the error.
    pub fn execute(&mut self, command: Command) -> Result<(), LedgerError> {
        match &command {
            Command::Open(id) => {
                if self.accounts.contains_key(id) {
                    return Err(LedgerError::AlreadyExists(*id));
                }
                self.accounts.insert(*id, Cents(0));
            }
            Command::Deposit(id, amount) => {
                let balance = self.balance_of(*id)?;
                if amount.0 == 0 {
                    return Err(LedgerError::ZeroAmount);
                }
                self.accounts.insert(*id, Cents(balance.0 + amount.0));
            }
            Command::Withdraw(id, amount) => {
                self.balance_of(*id)?;
                if amount.0 == 0 {
                    return Err(LedgerError::ZeroAmount);
                }
                let left = self.after_withdraw(*id, *amount)?;
                self.accounts.insert(*id, left);
            }
            Command::Transfer { from, to, amount } => {
                if from == to {
                    return Err(LedgerError::SameAccount);
                }
                self.balance_of(*from)?;
                let to_balance = self.balance_of(*to)?;
                if amount.0 == 0 {
                    return Err(LedgerError::ZeroAmount);
                }
                let left = self.after_withdraw(*from, *amount)?;
                self.accounts.insert(*from, left);
                self.accounts.insert(*to, Cents(to_balance.0 + amount.0));
            }
            Command::Close(id) => {
                if self.balance_of(*id)?.0 != 0 {
                    return Err(LedgerError::NotEmpty(*id));
                }
                self.accounts.remove(id);
            }
        }
        self.history.push(command);
        Ok(())
    }

    /// A ledger built by applying `commands` in order; the position and error of the first that fails.
    pub fn replay(commands: &[Command]) -> Result<Ledger, (usize, LedgerError)> {
        let mut ledger = Ledger::new();
        for (i, command) in commands.iter().enumerate() {
            ledger.execute(command.clone()).map_err(|e| (i, e))?;
        }
        Ok(ledger)
    }
}
