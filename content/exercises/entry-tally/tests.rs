#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_product() {
        let counts = tally(&["uva", "kiwi", "uva"]);
        assert_eq!(counts.len(), 2);
        assert_eq!(counts.get("uva"), Some(&2));
        assert_eq!(counts.get("kiwi"), Some(&1));
    }

    #[test]
    fn normalizes_names() {
        let counts = tally(&["Uva", "  uva ", "UVA"]);
        assert_eq!(counts.len(), 1);
        assert_eq!(counts.get("uva"), Some(&3));
    }

    #[test]
    fn skips_empty() {
        let counts = tally(&["", "   ", "pera"]);
        assert_eq!(counts.len(), 1);
        assert_eq!(counts.get("pera"), Some(&1));
    }
}
