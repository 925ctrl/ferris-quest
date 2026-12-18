use std::cmp::Ordering;
use std::ffi::{CStr, CString, c_char, c_int};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn atoi(s: *const c_char) -> c_int;
    fn strcmp(a: *const c_char, b: *const c_char) -> c_int;
}

/// The length in bytes of `text`.
pub fn c_len(text: &CStr) -> usize {
    // Your code here
    todo!("the length of {text:?}")
}

/// The number at the start of `text`, as C's `atoi` reads it; `None` if `text` has an interior nul.
pub fn parse_int(text: &str) -> Option<i32> {
    // Your code here
    todo!("parse {text:?}")
}

/// How `a` compares to `b` according to C's `strcmp`; `None` if either has an interior nul.
pub fn c_compare(a: &str, b: &str) -> Option<Ordering> {
    // Your code here
    todo!("compare {a:?} and {b:?}")
}
