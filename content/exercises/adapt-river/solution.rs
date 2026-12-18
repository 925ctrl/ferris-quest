/// "<name>: <weight>" for each pair.
pub fn pair_up(names: &[&str], weights: &[u32]) -> Vec<String> {
    names
        .iter()
        .zip(weights.iter())
        .map(|(n, w)| format!("{n}: {w}"))
        .collect()
}

/// How many times a value is greater than the one before.
pub fn rises(depths: &[u32]) -> usize {
    depths.windows(2).filter(|w| w[1] > w[0]).count()
}

/// The values from the start while they are less than `limit`.
pub fn until_deep(depths: &[u32], limit: u32) -> Vec<u32> {
    depths.iter().take_while(|&&d| d < limit).copied().collect()
}

/// Every letter of every word, in order.
pub fn letters(words: &[&str]) -> String {
    words
        .iter()
        .flat_map(|w| w.chars())
        .filter(|c| c.is_alphabetic())
        .collect()
}

/// The catches added up in groups of `size` (size must be > 0).
pub fn batch_totals(catches: &[u32], size: usize) -> Vec<u32> {
    catches.chunks(size).map(|c| c.iter().sum()).collect()
}
