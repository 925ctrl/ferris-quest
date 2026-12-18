#[derive(Debug, PartialEq)]
pub enum SellError {
    ZeroAmount,
    NotEnough { missing: u32 },
}

/// Sells `amount` units and returns how many are left.
pub fn sell(stock: u32, amount: u32) -> Result<u32, SellError> {
    if amount == 0 {
        return Err(SellError::ZeroAmount);
    }
    if amount > stock {
        return Err(SellError::NotEnough { missing: amount - stock });
    }
    Ok(stock - amount)
}
