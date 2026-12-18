use std::fmt;

#[derive(Debug, PartialEq)]
pub enum BridgeError {
    NoLoad,
    BadWeight(String),
    TooHeavy { weight: u32, max: u32 },
}

/// The weight of the load, if the bridge can hold it.
pub fn check_load(text: &str, max: u32) -> Result<u32, BridgeError> {
    // Your code here
    todo!("check {text} against {max}")
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Your code here: one message per case
        write!(f, "{self:?}")
    }
}
