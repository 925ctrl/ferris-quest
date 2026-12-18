use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum SellError {
    /// The market never had this product.
    Unknown,
    /// There are fewer units than asked for: how many there are.
    NotEnough(u32),
}

pub struct Market {
    stock: HashMap<String, u32>,
}

impl Market {
    /// A market with no stock.
    pub fn new() -> Self {
        Self { stock: HashMap::new() }
    }

    /// Adds `amount` units of `item`.
    pub fn restock(&mut self, item: &str, amount: u32) {
        *self.stock.entry(item.to_string()).or_insert(0) += amount;
    }

    /// How many units of `item` there are (0 if it never existed).
    pub fn stock(&self, item: &str) -> u32 {
        self.stock.get(item).copied().unwrap_or(0)
    }

    /// Sells `amount` units of `item` and returns how many are left.
    pub fn sell(&mut self, item: &str, amount: u32) -> Result<u32, SellError> {
        let Some(units) = self.stock.get_mut(item) else {
            return Err(SellError::Unknown);
        };
        if *units < amount {
            return Err(SellError::NotEnough(*units));
        }
        *units -= amount;
        Ok(*units)
    }

    /// The products with no units left, in alphabetical order.
    pub fn sold_out(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .stock
            .iter()
            .filter(|&(_, &units)| units == 0)
            .map(|(name, _)| name.clone())
            .collect();
        names.sort();
        names
    }
}
