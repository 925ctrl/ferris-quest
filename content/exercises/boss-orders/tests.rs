#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_product() {
        assert_eq!(parse_order("trigo 5"), Some(Order { product: Product::Wheat, amount: 5 }));
        assert_eq!(parse_order("leche 2"), Some(Order { product: Product::Milk, amount: 2 }));
        assert_eq!(parse_order("huevos 12"), Some(Order { product: Product::Eggs, amount: 12 }));
    }

    #[test]
    fn unknown_product() {
        assert_eq!(parse_order("pollos 3"), None);
    }

    #[test]
    fn bad_amount() {
        assert_eq!(parse_order("trigo cinco"), None);
        assert_eq!(parse_order("trigo -2"), None);
    }

    #[test]
    fn zero_amount() {
        assert_eq!(parse_order("leche 0"), None);
    }

    #[test]
    fn missing_parts() {
        assert_eq!(parse_order("trigo"), None);
        assert_eq!(parse_order(""), None);
    }
}
