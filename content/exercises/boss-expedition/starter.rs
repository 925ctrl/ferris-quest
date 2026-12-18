use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub struct Expedition {
    pub guide: String,
    pub boats: u32,
    pub lanterns: u32,
}

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    /// A line without `=`: its number, counting from 1.
    BadLine(usize),
    UnknownKey(String),
    BadNumber(ParseIntError),
    Missing(String),
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        // Your code here
        todo!("wrap {e}")
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Your code here: one message per case
        write!(f, "{self:?}")
    }
}

/// Reads an expedition scroll made of `key = value` lines.
pub fn parse_expedition(text: &str) -> Result<Expedition, ConfigError> {
    // Your code here
    todo!("read {} lines", text.lines().count())
}
