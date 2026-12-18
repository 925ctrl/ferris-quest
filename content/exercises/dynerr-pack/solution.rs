use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct Shortage {
    pub item: String,
    pub missing: u32,
}

impl fmt::Display for Shortage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "missing {} {}", self.missing, self.item)
    }
}

impl Error for Shortage {}

/// How many units are spare, from a line such as "rope 3 5".
pub fn pack(line: &str) -> Result<u32, Box<dyn Error>> {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() != 3 {
        return Err("expected: item needed have".into());
    }
    let needed: u32 = words[1].parse()?;
    let have: u32 = words[2].parse()?;
    if have < needed {
        return Err(Box::new(Shortage {
            item: words[0].to_string(),
            missing: needed - have,
        }));
    }
    Ok(have - needed)
}
