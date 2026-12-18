/// How many catches are greater than `limit`.
pub fn count_over(catches: &[u32], limit: u32) -> usize {
    catches.iter().filter(|&&c| c > limit).count()
}

/// Each name with `prefix` in front.
pub fn tag_all(names: &[&str], prefix: &str) -> Vec<String> {
    names.iter().map(|name| format!("{prefix}{name}")).collect()
}

/// The total so far after each catch.
pub fn running_total(catches: &[u32]) -> Vec<u32> {
    let mut total = 0;
    catches
        .iter()
        .map(|c| {
            total += c;
            total
        })
        .collect()
}
