#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_gets() {
        let mut cache = LruCache::new(3);
        assert!(cache.is_empty());
        assert_eq!(cache.put("sword", 30), None);
        assert_eq!(cache.get(&"sword"), Some(&30));
        assert_eq!(cache.get(&"bow"), None);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn evicts_least_recent() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.put("c", 3), Some(("a", 1)));
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    fn get_refreshes() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.get(&"a");
        assert_eq!(cache.put("c", 3), Some(("b", 2)));
        assert_eq!(cache.get(&"a"), Some(&1));
    }

    #[test]
    fn update_refreshes_without_evicting() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.put("a", 10), None);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.put("c", 3), Some(("b", 2)));
        assert_eq!(cache.get(&"a"), Some(&10));
    }

    #[test]
    fn handles_many_operations() {
        let mut cache = LruCache::new(10_000);
        for i in 0..200_000u32 {
            cache.put(i, i * 2);
            if i % 3 == 0 {
                cache.get(&(i / 2));
            }
        }
        assert_eq!(cache.len(), 10_000);
        assert_eq!(cache.get(&199_999), Some(&399_998));
    }
}
