use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
pub struct Bank {
    accounts: Arc<Mutex<HashMap<String, u32>>>,
}

impl Bank {
    pub fn new() -> Self {
        Bank { accounts: Arc::new(Mutex::new(HashMap::new())) }
    }

    pub fn open(&self, name: &str, coins: u32) {
        self.accounts.lock().unwrap().insert(name.to_string(), coins);
    }

    /// Adds `coins` and returns the new balance.
    pub fn deposit(&self, name: &str, coins: u32) -> Result<u32, String> {
        let mut accounts = self.accounts.lock().unwrap();
        match accounts.get_mut(name) {
            Some(balance) => {
                *balance += coins;
                Ok(*balance)
            }
            None => Err(format!("no account: {name}")),
        }
    }

    pub fn balance(&self, name: &str) -> Option<u32> {
        self.accounts.lock().unwrap().get(name).copied()
    }

    /// How many clones of this bank exist.
    pub fn owners(&self) -> usize {
        Arc::strong_count(&self.accounts)
    }
}

/// Pays `coins` to every name from its own thread; returns how many deposits failed.
pub fn payday(bank: &Bank, names: Vec<String>, coins: u32) -> usize {
    let handles: Vec<_> = names
        .into_iter()
        .map(|name| {
            let bank = bank.clone();
            thread::spawn(move || bank.deposit(&name, coins).is_err())
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).filter(|failed| *failed).count()
}
