pub mod kitchen {
    mod pantry {
        /// Removes the first `item` from `stock` and returns it.
        pub fn take(item: &str, stock: &mut Vec<String>) -> Option<String> {
            // Your code here
            todo!("take {item} from {stock:?}")
        }
    }

    mod stove {
        pub fn cook(item: &str) -> String {
            // Your code here
            todo!("cook {item}")
        }
    }

    pub use pantry::take;
    pub use stove::cook;

    /// Takes and cooks every item in order; on a missing one, leaves `stock` untouched.
    pub fn recipe(items: &[&str], stock: &mut Vec<String>) -> Result<Vec<String>, String> {
        // Your code here
        todo!("cook {items:?} from {stock:?}")
    }
}
