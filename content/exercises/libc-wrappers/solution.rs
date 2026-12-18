use std::cmp::Ordering;
use std::ffi::{CStr, CString, c_char, c_int};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn atoi(s: *const c_char) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
}

/// The length in bytes of `text`.
pub fn c_len(text: &CStr) -> usize {
    // SAFETY: a `&CStr` is always a valid nul-terminated string.
    unsafe { strlen(text.as_ptr()) }
}

/// The number at the start of `text`, as C's `atoi` reads it; `None` if `text` has an interior nul.
pub fn parse_int(text: &str) -> Option<i32> {
    let text = CString::new(text).ok()?;
    // SAFETY: `text` is a valid nul-terminated string that outlives the call.
    Some(unsafe { atoi(text.as_ptr()) })
}

/// How `a` compares to `b` according to C's `strcmp`; `None` if either has an interior nul.
pub fn c_compare(a: &str, b: &str) -> Option<Ordering> {
    let a = CString::new(a).ok()?;
    let b = CString::new(b).ok()?;
    // SAFETY: both are valid nul-terminated strings that outlive the call.
    let result = unsafe { strcmp(a.as_ptr(), b.as_ptr()) };
    Some(result.cmp(&0))
}
