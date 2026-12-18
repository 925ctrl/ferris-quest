use std::fmt;
use std::ops::Add;

// Your code here: add the derives
pub struct Gold(pub u32);

impl Add for Gold {
    type Output = Gold;

    fn add(self, other: Gold) -> Gold {
        // Your code here
        todo!("add {} and {}", self.0, other.0)
    }
}

impl fmt::Display for Gold {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Your code here
        write!(f, "{}", self.0)
    }
}

/// All the gold in every purse, added with `+`.
pub fn total(purses: &[Gold]) -> Gold {
    // Your code here
    todo!("add up {} purses", purses.len())
}
