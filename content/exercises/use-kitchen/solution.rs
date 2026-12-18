pub mod kitchen {
    mod pantry {
        /// Removes the first `item` from `stock` and returns it.
        pub fn take(item: &str, stock: &mut Vec<String>) -> Option<String> {
            let pos = stock.iter().position(|s| s == item)?;
            Some(stock.remove(pos))
        }
    }

    mod stove {
        pub fn cook(item: &str) -> String {
            format!("cooked {item}")
        }
    }

    pub use pantry::take;
    pub use stove::cook;

    /// Takes and cooks every item in order; on a missing one, leaves `stock` untouched.
    pub fn recipe(items: &[&str], stock: &mut Vec<String>) -> Result<Vec<String>, String> {
        let mut left = stock.clone();
        let mut dishes = Vec::new();
        for item in items {
            let food = take(item, &mut left).ok_or(format!("missing {item}"))?;
            dishes.push(cook(&food));
        }
        *stock = left;
        Ok(dishes)
    }
}
