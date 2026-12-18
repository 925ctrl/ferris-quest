#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_and_sorts() {
        let mut prices = vec![10, 4, 7];
        discount(&mut prices, 2);
        assert_eq!(prices, vec![2, 5, 8]);
    }

    #[test]
    fn never_below_one() {
        let mut prices = vec![3, 1, 6];
        discount(&mut prices, 5);
        assert_eq!(prices, vec![1, 1, 1]);
    }

    #[test]
    fn empty_stall() {
        let mut prices: Vec<u32> = Vec::new();
        discount(&mut prices, 3);
        assert!(prices.is_empty());
    }
}
