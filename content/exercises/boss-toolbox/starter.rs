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
                // Your code here
                todo!("a part {name} of {weight}")
            }

            pub fn weight(&self) -> u32 {
                // Your code here
                todo!("{}", self.weight)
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
                // Your code here
                todo!("a chest for {limit}")
            }

            /// Total weight inside.
            pub fn load(&self) -> u32 {
                // Your code here
                todo!("weigh {:?}", self.parts)
            }

            /// Weight that still fits.
            pub fn room(&self) -> u32 {
                // Your code here
                todo!("room under {}", self.limit)
            }

            pub fn names(&self) -> Vec<&str> {
                // Your code here
                todo!()
            }

            /// Stores the part, or gives it back if it does not fit.
            pub fn add(&mut self, part: Part) -> Result<(), Part> {
                // Your code here
                todo!("add {part:?}")
            }
        }
    }

    pub use chests::Chest;
    pub use parts::Part;

    /// Puts each part, in order, into the first chest where it fits, or into a new one.
    pub fn pack(parts: Vec<Part>, limit: u32) -> Result<Vec<Chest>, String> {
        // Your code here
        todo!("pack {parts:?} into chests of {limit}")
    }
}
