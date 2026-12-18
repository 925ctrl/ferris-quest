pub mod garden {
    fn label(plant: &str) -> String {
        format!("[{plant}]")
    }

    pub mod beds {
        pub fn plant(seed: &str) -> String {
            format!("{} planted", super::label(seed))
        }

        pub fn plant_all(seeds: &[&str]) -> Vec<String> {
            seeds.iter().map(|s| plant(s)).collect()
        }
    }

    pub mod tools {
        pub fn water(plant: &str) -> String {
            format!("{} watered", super::label(plant))
        }

        /// Plants and then waters one seed.
        pub fn tend(seed: &str) -> Vec<String> {
            vec![super::beds::plant(seed), water(seed)]
        }
    }
}

/// Tends every seed, in order.
pub fn morning(seeds: &[&str]) -> Vec<String> {
    seeds.iter().flat_map(|s| garden::tools::tend(s)).collect()
}
