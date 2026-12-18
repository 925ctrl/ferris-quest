use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub struct Config {
    pub name: String,
    pub port: u16,
    pub workers: u32,
}

#[derive(Debug)]
pub enum ConfigError {
    BadLine(usize),
    Missing(&'static str),
    BadNumber { key: String, source: ParseIntError },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Your code here
        write!(f, "{self:?}")
    }
}

impl Error for ConfigError {
    // Your code here: add `source`
}

pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    // Your code here
    todo!("parse {} lines", text.lines().count())
}
