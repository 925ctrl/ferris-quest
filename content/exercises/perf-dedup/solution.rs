use std::collections::{BTreeSet, HashSet};

/// The first value that shows up a second time, walking in order.
pub fn first_repeat(values: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    values.iter().copied().find(|&v| !seen.insert(v))
}

/// How many different values there are.
pub fn count_distinct(values: &[u32]) -> usize {
    values.iter().collect::<HashSet<_>>().len()
}

/// The values in both lists, without repeats, from smallest to largest.
pub fn common(a: &[u32], b: &[u32]) -> Vec<u32> {
    let in_b: HashSet<u32> = b.iter().copied().collect();
    let both: BTreeSet<u32> = a.iter().copied().filter(|v| in_b.contains(v)).collect();
    both.into_iter().collect()
}
