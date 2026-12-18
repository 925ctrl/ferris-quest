#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_spare() {
        assert_eq!(pack("rope 3 5").unwrap(), 2);
        assert_eq!(pack("lamp 1 1").unwrap(), 0);
    }

    #[test]
    fn shortage_message() {
        let s = Shortage { item: "rope".to_string(), missing: 2 };
        assert_eq!(s.to_string(), "missing 2 rope");
    }

    #[test]
    fn reports_shortage() {
        assert_eq!(pack("rope 5 3").unwrap_err().to_string(), "missing 2 rope");
    }

    #[test]
    fn passes_parse_error() {
        assert_eq!(pack("rope five 3").unwrap_err().to_string(), "invalid digit found in string");
    }

    #[test]
    fn rejects_bad_format() {
        assert_eq!(pack("rope 5").unwrap_err().to_string(), "expected: item needed have");
        assert_eq!(pack("rope 5 3 1").unwrap_err().to_string(), "expected: item needed have");
    }
}
