use std::num::ParseIntError;

/// Every reading, or the first error.
pub fn parse_all(text: &str) -> Result<Vec<u32>, ParseIntError> {
    // Your code here
    todo!("read all of {text}")
}

/// Only the readings that can be read.
pub fn parse_valid(text: &str) -> Vec<u32> {
    // Your code here
    todo!("read the good ones in {text}")
}

/// How many readings cannot be read.
pub fn count_broken(text: &str) -> usize {
    // Your code here
    todo!("count the broken ones in {text}")
}
