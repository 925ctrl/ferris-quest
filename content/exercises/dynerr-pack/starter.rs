use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct Shortage {
    pub item: String,
    pub missing: u32,
}

impl fmt::Display for Shortage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Your code here
        write!(f, "{self:?}")
    }
}

// Your code here: implement the Error trait for Shortage

/// How many units are spare, from a line such as "rope 3 5".
pub fn pack(line: &str) -> Result<u32, Box<dyn Error>> {
    // Your code here
    todo!("pack {line}")
}
