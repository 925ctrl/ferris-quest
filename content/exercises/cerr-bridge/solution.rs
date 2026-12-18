use std::fmt;

#[derive(Debug, PartialEq)]
pub enum BridgeError {
    NoLoad,
    BadWeight(String),
    TooHeavy { weight: u32, max: u32 },
}

/// The weight of the load, if the bridge can hold it.
pub fn check_load(text: &str, max: u32) -> Result<u32, BridgeError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(BridgeError::NoLoad);
    }
    let weight: u32 = text
        .parse()
        .map_err(|_| BridgeError::BadWeight(text.to_string()))?;
    if weight > max {
        return Err(BridgeError::TooHeavy { weight, max });
    }
    Ok(weight)
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BridgeError::NoLoad => write!(f, "nothing to carry"),
            BridgeError::BadWeight(text) => write!(f, "'{text}' is not a weight"),
            BridgeError::TooHeavy { weight, max } => {
                write!(f, "{weight} kg is over the limit of {max} kg")
            }
        }
    }
}
