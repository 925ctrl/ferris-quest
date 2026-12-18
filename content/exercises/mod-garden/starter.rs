pub mod garden {
    fn label(plant: &str) -> String {
        format!("[{plant}]")
    }

    pub mod beds {
        pub fn plant(seed: &str) -> String {
            // Your code here
            todo!("plant {seed}")
        }

        pub fn plant_all(seeds: &[&str]) -> Vec<String> {
            // Your code here
            todo!("plant {seeds:?}")
        }
    }

    pub mod tools {
        pub fn water(plant: &str) -> String {
            // Your code here
            todo!("water {plant}")
        }

        /// Plants and then waters one seed.
        pub fn tend(seed: &str) -> Vec<String> {
            // Your code here
            todo!("tend {seed}")
        }
    }
}

/// Tends every seed, in order.
pub fn morning(seeds: &[&str]) -> Vec<String> {
    // Your code here
    todo!("morning for {seeds:?}")
}
