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
        match self {
            Season::Spring => Season::Summer,
            Season::Summer => Season::Autumn,
            Season::Autumn => Season::Winter,
            Season::Winter => Season::Spring,
        }
    }

    /// What the farm plants in this season.
    pub fn crop(&self) -> &'static str {
        match self {
            Season::Spring => "fresas",
            Season::Summer => "maíz",
            Season::Autumn => "calabazas",
            Season::Winter => "nada",
        }
    }
}
