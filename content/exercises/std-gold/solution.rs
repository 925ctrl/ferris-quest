use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Gold(pub u32);

impl Add for Gold {
    type Output = Gold;

    fn add(self, other: Gold) -> Gold {
        Gold(self.0 + other.0)
    }
}

impl fmt::Display for Gold {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} gold", self.0)
    }
}

/// All the gold in every purse, added with `+`.
pub fn total(purses: &[Gold]) -> Gold {
    let mut sum = Gold::default();
    for purse in purses {
        sum = sum + *purse;
    }
    sum
}
