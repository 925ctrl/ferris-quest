#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_cheap_ones() {
        let prices = vec![3, 8, 5, 12, 1];
        assert_eq!(affordable(&prices, 5), vec![3, 5, 1]);
    }

    #[test]
    fn nothing_affordable() {
        assert_eq!(affordable(&[9, 7], 2), Vec::<u32>::new());
    }

    #[test]
    fn empty_market() {
        assert_eq!(affordable(&[], 10), Vec::<u32>::new());
    }
}
