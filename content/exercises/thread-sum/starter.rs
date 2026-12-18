use std::thread;

/// Adds up each group on its own thread; the sums come back in order.
pub fn sum_each(groups: Vec<Vec<u64>>) -> Vec<u64> {
    // Your code here
    todo!("spawn a thread per group of {groups:?} with {:?}", thread::current().id())
}

/// Adds up `numbers` split into `parts` pieces, one thread per piece.
pub fn parallel_sum(numbers: &[u64], parts: usize) -> u64 {
    // Your code here
    todo!("{} numbers in {parts} parts", numbers.len())
}
