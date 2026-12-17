#[derive(Debug, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    /// The season that follows this one.
    pub fn next(&self) -> Season {
        // Your code here
        todo!("the season after {self:?}")
    }

    /// What the farm plants in this season.
    pub fn crop(&self) -> &'static str {
        // Your code here
        todo!("what to plant in {self:?}")
    }
}
