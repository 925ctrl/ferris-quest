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
        // Your code here
        todo!("an empty market")
    }

    /// Adds `amount` units of `item`.
    pub fn restock(&mut self, item: &str, amount: u32) {
        // Your code here
        todo!("restock {amount} of {item} among {} products", self.stock.len())
    }

    /// How many units of `item` there are (0 if it never existed).
    pub fn stock(&self, item: &str) -> u32 {
        // Your code here
        todo!("count {item}")
    }

    /// Sells `amount` units of `item` and returns how many are left.
    pub fn sell(&mut self, item: &str, amount: u32) -> Result<u32, SellError> {
        // Your code here
        todo!("sell {amount} of {item}")
    }

    /// The products with no units left, in alphabetical order.
    pub fn sold_out(&self) -> Vec<String> {
        // Your code here
        todo!("list what is sold out")
    }
}
