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
    Box::into_raw(Box::new(Tally::new()))
}

/// Adds `n` as one more entry. Does nothing if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_add(t: *mut Tally, n: u32) {
    // SAFETY: the caller promises `t` is null or live; `as_mut` handles null.
    if let Some(tally) = unsafe { t.as_mut() } {
        tally.total += u64::from(n);
        tally.count += 1;
    }
}

/// The sum of all entries; 0 if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_total(t: *const Tally) -> u64 {
    // SAFETY: the caller promises `t` is null or live; `as_ref` handles null.
    unsafe { t.as_ref() }.map_or(0, |tally| tally.total)
}

/// How many entries were added; 0 if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_count(t: *const Tally) -> u32 {
    // SAFETY: the caller promises `t` is null or live; `as_ref` handles null.
    unsafe { t.as_ref() }.map_or(0, |tally| tally.count)
}

/// Frees the counter. Does nothing if `t` is null.
///
/// # Safety
///
/// `t` must be null or a live pointer from `fq_tally_new`, and must not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_tally_free(t: *mut Tally) {
    if !t.is_null() {
        // SAFETY: `t` came from Box::into_raw and the caller frees it only once.
        drop(unsafe { Box::from_raw(t) });
    }
}
