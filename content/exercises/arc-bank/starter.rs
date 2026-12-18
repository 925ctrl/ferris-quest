use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
pub struct Bank {
    accounts: Arc<Mutex<HashMap<String, u32>>>,
}

impl Bank {
    pub fn new() -> Self {
        // Your code here
        todo!()
    }

    pub fn open(&self, name: &str, coins: u32) {
        // Your code here
        todo!("open {name} with {coins} in {:?}", self.accounts)
    }

    /// Adds `coins` and returns the new balance.
    pub fn deposit(&self, name: &str, coins: u32) -> Result<u32, String> {
        // Your code here
        todo!("deposit {coins} for {name}")
    }

    pub fn balance(&self, name: &str) -> Option<u32> {
        // Your code here
        todo!("balance of {name}")
    }

    /// How many clones of this bank exist.
    pub fn owners(&self) -> usize {
        // Your code here
        todo!()
    }
}

/// Pays `coins` to every name from its own thread; returns how many deposits failed.
pub fn payday(bank: &Bank, names: Vec<String>, coins: u32) -> usize {
    // Your code here
    todo!("pay {coins} to {names:?} on {:?}", thread::current().id())
}
