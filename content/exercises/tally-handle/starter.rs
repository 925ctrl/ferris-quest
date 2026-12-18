use std::sync::atomic::{AtomicUsize, Ordering};

/// How many `Tally` values exist right now (the tests use it to check frees).
pub static TALLIES_ALIVE: AtomicUsize = AtomicUsize::new(0);

pub struct Tally {
    total: u64,
    count: u32,
}

impl Tally {
    fn new() -> Tally {
        TALLIES_ALIVE.fetch_add(1, Ordering::SeqCst);
        Tally { total: 0, count: 0 }
    }
}

impl Drop for Tally {
    fn drop(&mut self) {
        TALLIES_ALIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Creates an empty counter. Free it with `fq_tally_free`.
#[unsafe(no_mangle)]
pub extern "C" fn fq_tally_new() -> *mut Tally {
    // Your code here
    todo!("a new tally on the heap")
}

/// Adds `n` as one more entry. Does nothing if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_add(t: *mut Tally, n: u32) {
    // Your code here
    todo!("add {n} to {t:?}")
}

/// The sum of all entries; 0 if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_total(t: *const Tally) -> u64 {
    // Your code here
    todo!("the total of {t:?}")
}

/// How many entries were added; 0 if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_count(t: *const Tally) -> u32 {
    // Your code here
    todo!("the count of {t:?}")
}

/// Frees the counter. Does nothing if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`, and must not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_free(t: *mut Tally) {
    // Your code here
    todo!("free {t:?}")
}
