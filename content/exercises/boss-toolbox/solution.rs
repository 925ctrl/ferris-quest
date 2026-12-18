pub mod toolbox {
    pub mod parts {
        #[derive(Debug, Clone, PartialEq)]
        pub struct Part {
            pub name: String,
            weight: u32,
        }

        impl Part {
            /// A part weighing from 1 to 100.
            pub fn new(name: &str, weight: u32) -> Result<Part, String> {
                if !(1..=100).contains(&weight) {
                    return Err(format!("bad weight: {weight}"));
                }
                Ok(Part { name: name.to_string(), weight })
            }

            pub fn weight(&self) -> u32 {
                self.weight
            }
        }
    }

    pub mod chests {
        use super::parts::Part;

        #[derive(Debug)]
        pub struct Chest {
            limit: u32,
            parts: Vec<Part>,
        }

        impl Chest {
            pub fn new(limit: u32) -> Chest {
                Chest { limit, parts: Vec::new() }
            }

            /// Total weight inside.
            pub fn load(&self) -> u32 {
                self.parts.iter().map(|p| p.weight()).sum()
            }

            /// Weight that still fits.
            pub fn room(&self) -> u32 {
                self.limit - self.load()
            }

            pub fn names(&self) -> Vec<&str> {
                self.parts.iter().map(|p| p.name.as_str()).collect()
            }

            /// Stores the part, or gives it back if it does not fit.
            pub fn add(&mut self, part: Part) -> Result<(), Part> {
                if part.weight() > self.room() {
                    return Err(part);
                }
                self.parts.push(part);
                Ok(())
            }
        }
    }

    pub use chests::Chest;
    pub use parts::Part;

    /// Puts each part, in order, into the first chest where it fits, or into a new one.
    pub fn pack(parts: Vec<Part>, limit: u32) -> Result<Vec<Chest>, String> {
        let mut chests: Vec<Chest> = Vec::new();
        for part in parts {
            if part.weight() > limit {
                return Err(format!("too heavy: {}", part.name));
            }
            let target = match chests.iter_mut().find(|c| c.room() >= part.weight()) {
                Some(chest) => chest,
                None => {
                    chests.push(Chest::new(limit));
                    chests.last_mut().expect("just pushed")
                }
            };
            target.add(part).map_err(|p| format!("too heavy: {}", p.name))?;
        }
        Ok(chests)
    }
}
