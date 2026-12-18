#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, units: u32) -> (String, u32) {
        (String::from(name), units)
    }

    #[test]
    fn sums_and_sorts() {
        assert_eq!(daily_report("uva 3\npan 2\nuva 4"), vec![entry("pan", 2), entry("uva", 7)]);
    }

    #[test]
    fn normalizes_names() {
        assert_eq!(daily_report("  Miel 1\nMIEL   2"), vec![entry("miel", 3)]);
    }

    #[test]
    fn skips_bad_lines() {
        assert_eq!(daily_report("pan dos\n\nhigo\nqueso 5 extra\nhigo 1"), vec![entry("higo", 1)]);
    }

    #[test]
    fn picks_best_seller() {
        let report = daily_report("uva 3\npan 2\nuva 4");
        assert_eq!(best_seller(&report), Some(String::from("uva")));
        assert_eq!(best_seller(&[]), None);
    }

    #[test]
    fn best_seller_tie() {
        let report = vec![entry("higo", 5), entry("pan", 5), entry("queso", 1)];
        assert_eq!(best_seller(&report), Some(String::from("higo")));
    }
}
