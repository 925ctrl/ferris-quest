use std::collections::HashMap;
use std::sync::Mutex;
use std::thread;

/// Counts the votes with `workers` threads sharing one map.
pub fn tally(votes: &[&str], workers: usize) -> HashMap<String, u32> {
    let counts = Mutex::new(HashMap::new());
    let size = votes.len().div_ceil(workers.max(1)).max(1);
    thread::scope(|s| {
        let counts = &counts;
        for part in votes.chunks(size) {
            s.spawn(move || {
                for vote in part {
                    *counts.lock().unwrap().entry(vote.to_string()).or_insert(0) += 1;
                }
            });
        }
    });
    counts.into_inner().unwrap()
}

pub struct Armory {
    weapons: Mutex<Vec<String>>,
}

impl Armory {
    pub fn new() -> Self {
        Armory { weapons: Mutex::new(Vec::new()) }
    }

    pub fn store(&self, weapon: &str) {
        self.weapons.lock().unwrap().push(weapon.to_string());
    }

    /// Takes out the last weapon stored.
    pub fn take(&self) -> Option<String> {
        self.weapons.lock().unwrap().pop()
    }

    pub fn count(&self) -> usize {
        self.weapons.lock().unwrap().len()
    }
}
