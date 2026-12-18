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
        Config { values: RwLock::new(HashMap::new()), reads: AtomicUsize::new(0), writes: AtomicUsize::new(0) }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.values.read().unwrap().get(key).cloned()
    }

    pub fn set(&self, key: &str, value: &str) {
        self.values.write().unwrap().insert(key.to_string(), value.to_string());
        self.writes.fetch_add(1, Ordering::Relaxed);
    }

    pub fn reads(&self) -> usize {
        self.reads.load(Ordering::Relaxed)
    }

    pub fn writes(&self) -> usize {
        self.writes.load(Ordering::Relaxed)
    }
}

/// `threads` threads read every key; returns how many values were found in total.
pub fn read_storm(config: &Config, keys: &[&str], threads: usize) -> usize {
    thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| s.spawn(|| keys.iter().filter(|k| config.get(k).is_some()).count()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}
