#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn counts_words() {
        assert_eq!(word_counts(&["the king", "a b c", ""]), vec![2, 3, 0]);
    }

    #[test]
    fn no_texts() {
        assert!(word_counts(&[]).is_empty());
    }

    #[test]
    fn uppercases_in_place() {
        let mut lines = strings(&["ana", "Leo", "mia"]);
        uppercase_all(&mut lines, 2);
        assert_eq!(lines, strings(&["ANA", "LEO", "MIA"]));
    }

    #[test]
    fn odd_parts() {
        let mut lines = strings(&["a", "b"]);
        uppercase_all(&mut lines, 5);
        assert_eq!(lines, strings(&["A", "B"]));
        uppercase_all(&mut lines, 0);
        assert_eq!(lines, strings(&["A", "B"]));
        let mut none: Vec<String> = Vec::new();
        uppercase_all(&mut none, 3);
        assert!(none.is_empty());
    }
}
