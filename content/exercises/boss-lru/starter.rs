use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// A cache that evicts the least recently used entry when it is full.
pub struct LruCache<K, V> {
    capacity: usize,
    tick: u64,
    entries: HashMap<K, (V, u64)>,
    order: BTreeMap<u64, K>,
}

impl<K: Clone + Eq + Hash, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> LruCache<K, V> {
        assert!(capacity > 0, "capacity must be at least 1");
        LruCache { capacity, tick: 0, entries: HashMap::new(), order: BTreeMap::new() }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        // Your code here
        let _ = key;
        todo!("read and refresh a key (tick {}, {} in order)", self.tick, self.order.len())
    }

    /// Stores or updates `key`; returns the evicted entry, if any.
    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        // Your code here
        let _ = (key, value);
        todo!("store a key in a cache of capacity {}", self.capacity)
    }
}
