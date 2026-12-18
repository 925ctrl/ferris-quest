use std::mem;

/// Two mutable references to two different elements, or `None` if `i == j` or either is out of bounds.
pub fn pair_mut<T>(values: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)> {
    if i == j || i >= values.len() || j >= values.len() {
        return None;
    }
    let ptr = values.as_mut_ptr();
    // SAFETY: `i` and `j` are in bounds and different, so the two references never overlap.
    unsafe { Some((&mut *ptr.add(i), &mut *ptr.add(j))) }
}

/// Swaps the first and the last element; does nothing with fewer than two.
pub fn swap_ends<T>(values: &mut [T]) {
    let len = values.len();
    if len >= 2 {
        if let Some((first, last)) = pair_mut(values, 0, len - 1) {
            mem::swap(first, last);
        }
    }
}
