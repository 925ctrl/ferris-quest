use std::collections::HashMap;
use std::sync::Mutex;
use std::thread;

/// Counts the votes with `workers` threads sharing one map.
pub fn tally(votes: &[&str], workers: usize) -> HashMap<String, u32> {
    // Your code here
    todo!("tally {votes:?} with {workers} workers on {:?}", thread::current().id())
}

pub struct Armory {
    weapons: Mutex<Vec<String>>,
}

impl Armory {
    pub fn new() -> Self {
        // Your code here
        todo!()
    }

    pub fn store(&self, weapon: &str) {
        // Your code here
        todo!("store {weapon} in {:?}", self.weapons)
    }

    /// Takes out the last weapon stored.
    pub fn take(&self) -> Option<String> {
        // Your code here
        todo!()
    }

    pub fn count(&self) -> usize {
        // Your code here
        todo!()
    }
}
