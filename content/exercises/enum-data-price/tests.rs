#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egg_price() {
        assert_eq!(price(&Product::Egg), 2);
    }

    #[test]
    fn milk_price() {
        assert_eq!(price(&Product::Milk(4)), 12);
    }

    #[test]
    fn wool_price() {
        assert_eq!(price(&Product::Wool { kilos: 3, dyed: false }), 30);
    }

    #[test]
    fn dyed_wool_price() {
        assert_eq!(price(&Product::Wool { kilos: 3, dyed: true }), 35);
    }
}
