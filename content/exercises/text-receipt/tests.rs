#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_lines() {
        assert_eq!(receipt_total("3 2\n1 10\n4 1"), 20);
    }

    #[test]
    fn messy_spaces() {
        assert_eq!(receipt_total("  2   5 \n\n 1 1"), 11);
    }

    #[test]
    fn skips_bad_lines() {
        assert_eq!(receipt_total("2 3\nmucho 4\n5\n1 x"), 6);
    }

    #[test]
    fn empty_note() {
        assert_eq!(receipt_total(""), 0);
    }
}
