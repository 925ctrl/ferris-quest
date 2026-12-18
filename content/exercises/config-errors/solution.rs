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
        match self {
            ConfigError::BadLine(line) => write!(f, "line {line}: expected key = value"),
            ConfigError::Missing(key) => write!(f, "missing key {key}"),
            ConfigError::BadNumber { key, .. } => write!(f, "{key} is not a valid number"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
}

pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let mut name = None;
    let mut port = None;
    let mut workers = None;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(ConfigError::BadLine(i + 1))?;
        let (key, value) = (key.trim(), value.trim());
        let number_error = |source| ConfigError::BadNumber { key: key.to_string(), source };
        match key {
            "name" => name = Some(value.to_string()),
            "port" => port = Some(value.parse().map_err(number_error)?),
            "workers" => workers = Some(value.parse().map_err(number_error)?),
            _ => {}
        }
    }
    Ok(Config {
        name: name.ok_or(ConfigError::Missing("name"))?,
        port: port.ok_or(ConfigError::Missing("port"))?,
        workers: workers.ok_or(ConfigError::Missing("workers"))?,
    })
}
