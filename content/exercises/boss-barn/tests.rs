#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_empty() {
        let barn = Barn::new();
        assert_eq!(barn.count(Product::Wheat), 0);
        assert_eq!(barn.count(Product::Milk), 0);
        assert_eq!(barn.count(Product::Eggs), 0);
    }

    #[test]
    fn stores_each_product() {
        let mut barn = Barn::new();
        barn.store(Product::Wheat, 5);
        barn.store(Product::Milk, 2);
        barn.store(Product::Eggs, 12);
        barn.store(Product::Eggs, 6);
        assert_eq!(barn.count(Product::Wheat), 5);
        assert_eq!(barn.count(Product::Milk), 2);
        assert_eq!(barn.count(Product::Eggs), 18);
    }

    #[test]
    fn takes_and_reports_rest() {
        let mut barn = Barn::new();
        barn.store(Product::Eggs, 12);
        assert_eq!(barn.take(Product::Eggs, 4), Ok(8));
        assert_eq!(barn.count(Product::Eggs), 8);
    }

    #[test]
    fn refuses_too_much() {
        let mut barn = Barn::new();
        barn.store(Product::Milk, 2);
        assert_eq!(barn.take(Product::Milk, 3), Err(BarnError::NotEnough));
        assert_eq!(barn.count(Product::Milk), 2);
    }
}
