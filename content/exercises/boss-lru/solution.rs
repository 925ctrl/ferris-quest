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

    /// Marks `key` (which must be present) as just used.
    fn touch(&mut self, key: &K) {
        self.tick += 1;
        if let Some((_, used)) = self.entries.get_mut(key) {
            self.order.remove(used);
            *used = self.tick;
            self.order.insert(self.tick, key.clone());
        }
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.touch(key);
        self.entries.get(key).map(|(value, _)| value)
    }

    /// Stores or updates `key`; returns the evicted entry, if any.
    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some((old, _)) = self.entries.get_mut(&key) {
            *old = value;
            self.touch(&key);
            return None;
        }
        let mut evicted = None;
        if self.entries.len() == self.capacity {
            if let Some((_, oldest)) = self.order.pop_first() {
                evicted = self.entries.remove(&oldest).map(|(value, _)| (oldest, value));
            }
        }
        self.tick += 1;
        self.order.insert(self.tick, key.clone());
        self.entries.insert(key, (value, self.tick));
        evicted
    }
}
