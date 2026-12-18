#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all() {
        assert_eq!(parse_all("4 8 15"), Ok(vec![4, 8, 15]));
    }

    #[test]
    fn all_fails_on_bad() {
        assert!(parse_all("4 ?? 15").is_err());
    }

    #[test]
    fn keeps_valid() {
        assert_eq!(parse_valid("4 ?? 15 broken 16"), vec![4, 15, 16]);
    }

    #[test]
    fn counts_broken() {
        assert_eq!(count_broken("4 ?? 15 broken 16"), 2);
        assert_eq!(count_broken("1 2"), 0);
    }
}
