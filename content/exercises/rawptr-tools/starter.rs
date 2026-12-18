/// Swaps the values `a` and `b` point to.
///
/// # Safety
///
/// `a` and `b` must be valid, aligned pointers to live `i32`s (they may be equal).
pub unsafe fn swap_raw(a: *mut i32, b: *mut i32) {
    // Your code here
    todo!("swap what {a:?} and {b:?} point to")
}

/// Adds up `len` consecutive numbers starting at `ptr`.
///
/// # Safety
///
/// `ptr` must point to at least `len` live, consecutive `i32`s.
pub unsafe fn sum_raw(ptr: *const i32, len: usize) -> i32 {
    // Your code here
    todo!("add {len} numbers from {ptr:?}")
}

/// The number `ptr` points to, or 0 if it is null.
///
/// # Safety
///
/// `ptr` must be null or point to a live `i32`.
pub unsafe fn first_or_zero(ptr: *const i32) -> i32 {
    // Your code here
    todo!("read {ptr:?} unless it is null")
}
