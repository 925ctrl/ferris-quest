use std::num::ParseIntError;

/// Every reading, or the first error.
pub fn parse_all(text: &str) -> Result<Vec<u32>, ParseIntError> {
    text.split_whitespace().map(|w| w.parse::<u32>()).collect()
}

/// Only the readings that can be read.
pub fn parse_valid(text: &str) -> Vec<u32> {
    text.split_whitespace().filter_map(|w| w.parse().ok()).collect()
}

/// How many readings cannot be read.
pub fn count_broken(text: &str) -> usize {
    text.split_whitespace()
        .filter(|w| w.parse::<u32>().is_err())
        .count()
}
