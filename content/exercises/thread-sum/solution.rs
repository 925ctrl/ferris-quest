use std::thread;

/// Adds up each group on its own thread; the sums come back in order.
pub fn sum_each(groups: Vec<Vec<u64>>) -> Vec<u64> {
    let handles: Vec<_> = groups
        .into_iter()
        .map(|group| thread::spawn(move || group.iter().sum::<u64>()))
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

/// Adds up `numbers` split into `parts` pieces, one thread per piece.
pub fn parallel_sum(numbers: &[u64], parts: usize) -> u64 {
    let size = numbers.len().div_ceil(parts.max(1)).max(1);
    let groups = numbers.chunks(size).map(|c| c.to_vec()).collect();
    sum_each(groups).iter().sum()
}
