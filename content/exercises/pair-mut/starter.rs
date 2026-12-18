/// Two mutable references to two different elements, or `None` if `i == j` or either is out of bounds.
pub fn pair_mut<T>(values: &mut [T], i: usize, j: usize) -> Option<(&mut T, &mut T)> {
    // Your code here
    todo!("elements {i} and {j} of a slice of {}", values.len())
}

/// Swaps the first and the last element; does nothing with fewer than two.
pub fn swap_ends<T>(values: &mut [T]) {
    // Your code here
    todo!("swap the ends of a slice of {}", values.len())
}
