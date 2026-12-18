use std::alloc::{self, Layout};
use std::ptr::NonNull;
use std::slice;

/// A growable array over raw memory.
/// Invariant: the first `len` slots are initialized, and `len <= cap`.
pub struct MiniVec<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
}

impl<T> MiniVec<T> {
    pub fn new() -> MiniVec<T> {
        assert!(size_of::<T>() != 0, "MiniVec does not support zero-sized types");
        MiniVec { ptr: NonNull::dangling(), cap: 0, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Doubles the capacity (4 the first time), moving the elements if needed.
    fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };
        let new_layout = Layout::array::<T>(new_cap).expect("capacity overflow");
        let new_ptr = if self.cap == 0 {
            // SAFETY: `new_layout` has a non-zero size (T is not zero-sized and new_cap > 0).
            unsafe { alloc::alloc(new_layout) }
        } else {
            let old_layout = Layout::array::<T>(self.cap).expect("capacity overflow");
            // SAFETY: `ptr` was allocated with `old_layout`, and the new size is non-zero.
            unsafe { alloc::realloc(self.ptr.as_ptr().cast(), old_layout, new_layout.size()) }
        };
        self.ptr = match NonNull::new(new_ptr.cast::<T>()) {
            Some(ptr) => ptr,
            None => alloc::handle_alloc_error(new_layout),
        };
        self.cap = new_cap;
    }

    pub fn push(&mut self, value: T) {
        // Your code here
        let _ = value;
        todo!("grow if needed, then write the value after the last one")
    }

    pub fn pop(&mut self) -> Option<T> {
        // Your code here
        todo!("take out the last value")
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        // Your code here
        todo!("the value at {index}")
    }

    pub fn as_slice(&self) -> &[T] {
        // Your code here
        todo!("the first {} values as a slice", self.len)
    }
}

impl<T> Drop for MiniVec<T> {
    fn drop(&mut self) {
        // Your code here: drop the remaining values, then give the memory back
    }
}
