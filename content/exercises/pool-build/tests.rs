#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn has_size() {
        assert_eq!(ThreadPool::new(3).size(), 3);
    }

    #[test]
    #[should_panic(expected = "pool needs at least one worker")]
    fn zero_workers_panics() {
        ThreadPool::new(0);
    }

    #[test]
    fn drop_finishes_all_jobs() {
        let counter = Arc::new(AtomicUsize::new(0));
        let pool = ThreadPool::new(4);
        for _ in 0..50 {
            let counter = Arc::clone(&counter);
            pool.execute(move || {
                thread::sleep(Duration::from_millis(2));
                counter.fetch_add(1, Ordering::SeqCst);
            });
        }
        drop(pool);
        assert_eq!(counter.load(Ordering::SeqCst), 50);
    }

    #[test]
    fn counts_completed() {
        let pool = ThreadPool::new(2);
        for _ in 0..10 {
            pool.execute(|| {});
        }
        let start = Instant::now();
        while pool.completed() < 10 && start.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(pool.completed(), 10);
    }

    #[test]
    fn maps_in_order() {
        let pool = ThreadPool::new(3);
        let squares = map_parallel(&pool, (1..=20).collect(), |x| x * x);
        assert_eq!(squares, (1..=20).map(|x| x * x).collect::<Vec<u64>>());
        assert!(map_parallel(&pool, Vec::new(), |x| x).is_empty());
    }
}
