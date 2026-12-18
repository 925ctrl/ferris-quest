#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_list() {
        let prices = price_list(&[("uva", 3), ("kiwi", 2)]);
        assert_eq!(prices.len(), 2);
        assert_eq!(prices.get("uva"), Some(&3));
        assert_eq!(prices.get("kiwi"), Some(&2));
    }

    #[test]
    fn keeps_lowest_price() {
        let prices = price_list(&[("uva", 3), ("uva", 1), ("uva", 5)]);
        assert_eq!(prices.len(), 1);
        assert_eq!(prices.get("uva"), Some(&1));
    }

    #[test]
    fn costs_known_product() {
        let prices = price_list(&[("uva", 3), ("kiwi", 2)]);
        assert_eq!(cost(&prices, "kiwi", 4), Some(8));
    }

    #[test]
    fn unknown_product() {
        let prices = price_list(&[("uva", 3)]);
        assert_eq!(cost(&prices, "mango", 1), None);
    }
}
