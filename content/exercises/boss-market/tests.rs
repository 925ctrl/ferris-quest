#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restocks_and_counts() {
        let mut market = Market::new();
        market.restock("pera", 5);
        market.restock("pera", 3);
        market.restock("higo", 2);
        assert_eq!(market.stock("pera"), 8);
        assert_eq!(market.stock("higo"), 2);
        assert_eq!(market.stock("mango"), 0);
    }

    #[test]
    fn sells_and_reports_rest() {
        let mut market = Market::new();
        market.restock("pera", 8);
        assert_eq!(market.sell("pera", 3), Ok(5));
        assert_eq!(market.stock("pera"), 5);
    }

    #[test]
    fn unknown_item() {
        let mut market = Market::new();
        assert_eq!(market.sell("mango", 1), Err(SellError::Unknown));
    }

    #[test]
    fn not_enough() {
        let mut market = Market::new();
        market.restock("higo", 2);
        assert_eq!(market.sell("higo", 4), Err(SellError::NotEnough(2)));
        assert_eq!(market.stock("higo"), 2);
    }

    #[test]
    fn lists_sold_out() {
        let mut market = Market::new();
        market.restock("uva", 3);
        market.restock("pera", 1);
        market.restock("higo", 2);
        assert_eq!(market.sold_out(), Vec::<String>::new());
        assert_eq!(market.sell("uva", 3), Ok(0));
        assert_eq!(market.sell("higo", 2), Ok(0));
        assert_eq!(market.sold_out(), vec!["higo", "uva"]);
    }
}
