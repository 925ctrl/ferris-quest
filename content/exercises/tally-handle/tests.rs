#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn starts_empty() {
        let t = fq_tally_new();
        assert!(!t.is_null());
        // SAFETY: `t` is live until it is freed at the end.
        unsafe {
            assert_eq!(fq_tally_total(t), 0);
            assert_eq!(fq_tally_count(t), 0);
            fq_tally_free(t);
        }
    }

    #[test]
    fn adds_entries() {
        let t = fq_tally_new();
        // SAFETY: `t` is live until it is freed at the end.
        unsafe {
            fq_tally_add(t, 5);
            fq_tally_add(t, 10);
            fq_tally_add(t, 0);
            assert_eq!(fq_tally_total(t), 15);
            assert_eq!(fq_tally_count(t), 3);
            fq_tally_free(t);
        }
    }

    #[test]
    fn counters_are_independent() {
        let a = fq_tally_new();
        let b = fq_tally_new();
        // SAFETY: both are live until they are freed at the end.
        unsafe {
            fq_tally_add(a, 7);
            fq_tally_add(b, u32::MAX);
            fq_tally_add(b, u32::MAX);
            assert_eq!(fq_tally_total(a), 7);
            assert_eq!(fq_tally_total(b), 2 * u64::from(u32::MAX));
            assert_eq!(fq_tally_count(b), 2);
            fq_tally_free(a);
            fq_tally_free(b);
        }
    }

    #[test]
    fn null_is_harmless() {
        // SAFETY: every function accepts a null pointer.
        unsafe {
            fq_tally_add(ptr::null_mut(), 3);
            assert_eq!(fq_tally_total(ptr::null()), 0);
            assert_eq!(fq_tally_count(ptr::null()), 0);
            fq_tally_free(ptr::null_mut());
        }
    }

    #[test]
    fn free_drops_tally() {
        // Other tests run in parallel, so make many and check that all of ours are gone.
        let tallies: Vec<_> = (0..50).map(|_| fq_tally_new()).collect();
        assert!(TALLIES_ALIVE.load(std::sync::atomic::Ordering::SeqCst) >= 50);
        for t in tallies {
            // SAFETY: each `t` is live and freed once.
            unsafe { fq_tally_free(t) };
        }
        assert!(TALLIES_ALIVE.load(std::sync::atomic::Ordering::SeqCst) < 50);
    }
}
