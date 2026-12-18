use std::collections::HashMap;
use std::sync::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub struct Config {
    values: RwLock<HashMap<String, String>>,
    reads: AtomicUsize,
    writes: AtomicUsize,
}

impl Config {
    pub fn new() -> Self {
        // Your code here
        todo!()
    }

    pub fn get(&self, key: &str) -> Option<String> {
        // Your code here
        todo!("get {key} from {:?}", self.values)
    }

    pub fn set(&self, key: &str, value: &str) {
        // Your code here
        todo!("set {key} = {value}")
    }

    pub fn reads(&self) -> usize {
        // Your code here
        todo!("{:?}", self.reads.load(Ordering::Relaxed))
    }

    pub fn writes(&self) -> usize {
        // Your code here
        todo!("{:?}", self.writes)
    }
}

/// `threads` threads read every key; returns how many values were found in total.
pub fn read_storm(config: &Config, keys: &[&str], threads: usize) -> usize {
    // Your code here
    todo!("{threads} threads read {keys:?} from {:?}", thread::current().id())
}
