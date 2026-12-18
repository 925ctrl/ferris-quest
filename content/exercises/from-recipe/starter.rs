use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum PotionError {
    MissingColon,
    NoName,
    BadAmount(ParseIntError),
}

impl From<ParseIntError> for PotionError {
    fn from(e: ParseIntError) -> Self {
        // Your code here
        todo!("wrap {e}")
    }
}

/// Reads one line such as "toad eye: 3".
pub fn parse_ingredient(line: &str) -> Result<(String, u32), PotionError> {
    // Your code here
    todo!("read {line}")
}

/// All the drops in the recipe, skipping empty lines.
pub fn total_drops(recipe: &str) -> Result<u32, PotionError> {
    // Your code here
    todo!("add up {recipe}")
}
