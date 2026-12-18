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
        ConfigError::BadNumber(e)
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::BadLine(n) => write!(f, "line {n}: expected key = value"),
            ConfigError::UnknownKey(key) => write!(f, "unknown key: {key}"),
            ConfigError::BadNumber(e) => write!(f, "bad number: {e}"),
            ConfigError::Missing(key) => write!(f, "missing key: {key}"),
        }
    }
}

/// Reads an expedition scroll made of `key = value` lines.
pub fn parse_expedition(text: &str) -> Result<Expedition, ConfigError> {
    let mut guide = None;
    let mut boats = None;
    let mut lanterns = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(ConfigError::BadLine(i + 1))?;
        let value = value.trim();
        match key.trim() {
            "guide" => guide = Some(value.to_string()),
            "boats" => boats = Some(value.parse()?),
            "lanterns" => lanterns = Some(value.parse()?),
            other => return Err(ConfigError::UnknownKey(other.to_string())),
        }
    }
    Ok(Expedition {
        guide: guide.ok_or(ConfigError::Missing("guide".to_string()))?,
        boats: boats.ok_or(ConfigError::Missing("boats".to_string()))?,
        lanterns: lanterns.ok_or(ConfigError::Missing("lanterns".to_string()))?,
    })
}
