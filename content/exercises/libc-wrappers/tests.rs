#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_c_strings() {
        assert_eq!(c_len(c"dragón"), 7);
        assert_eq!(c_len(c""), 0);
    }

    #[test]
    fn parses_numbers() {
        assert_eq!(parse_int("42"), Some(42));
        assert_eq!(parse_int("-7 coins"), Some(-7));
    }

    #[test]
    fn rejects_interior_nul() {
        assert_eq!(parse_int("4\0 2"), None);
    }

    #[test]
    fn compares_texts() {
        assert_eq!(c_compare("apple", "banana"), Some(Ordering::Less));
        assert_eq!(c_compare("rust", "rust"), Some(Ordering::Equal));
        assert_eq!(c_compare("zebra", "ant"), Some(Ordering::Greater));
        assert_eq!(c_compare("a\0b", "a"), None);
    }
}
