#[derive(Debug, PartialEq)]
pub enum SellError {
    ZeroAmount,
    NotEnough { missing: u32 },
}

/// Sells `amount` units and returns how many are left.
pub fn sell(stock: u32, amount: u32) -> Result<u32, SellError> {
    // Your code here
    todo!("sell {amount} of {stock}")
}
