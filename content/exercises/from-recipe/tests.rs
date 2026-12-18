#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_parse_error() {
        let e = "x".parse::<u32>().unwrap_err();
        assert_eq!(PotionError::from(e.clone()), PotionError::BadAmount(e));
    }

    #[test]
    fn parses_ingredient() {
        assert_eq!(parse_ingredient(" toad eye : 3 "), Ok(("toad eye".to_string(), 3)));
    }

    #[test]
    fn missing_colon() {
        assert_eq!(parse_ingredient("snail slime"), Err(PotionError::MissingColon));
    }

    #[test]
    fn no_name() {
        assert_eq!(parse_ingredient("  : 4"), Err(PotionError::NoName));
    }

    #[test]
    fn bad_amount() {
        assert!(matches!(parse_ingredient("moss: lots"), Err(PotionError::BadAmount(_))));
    }

    #[test]
    fn totals_recipe() {
        assert_eq!(total_drops("toad eye: 3\n\nmoss: 4\n"), Ok(7));
    }

    #[test]
    fn total_stops_at_error() {
        assert_eq!(total_drops("moss: 4\nslime"), Err(PotionError::MissingColon));
    }
}
