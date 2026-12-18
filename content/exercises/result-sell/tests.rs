#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sells() {
        assert_eq!(sell(10, 3), Ok(7));
    }

    #[test]
    fn sells_everything() {
        assert_eq!(sell(5, 5), Ok(0));
    }

    #[test]
    fn zero_amount() {
        assert_eq!(sell(10, 0), Err(SellError::ZeroAmount));
    }

    #[test]
    fn not_enough() {
        assert_eq!(sell(4, 7), Err(SellError::NotEnough { missing: 3 }));
    }
}
