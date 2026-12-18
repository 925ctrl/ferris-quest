#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_over_limit() {
        assert_eq!(count_over(&[3, 12, 7, 15, 1], 5), 3);
    }

    #[test]
    fn tags_names() {
        assert_eq!(tag_all(&["trout", "eel"], "river-"), vec!["river-trout", "river-eel"]);
    }

    #[test]
    fn running_totals() {
        assert_eq!(running_total(&[2, 5, 1]), vec![2, 7, 8]);
    }

    #[test]
    fn empty_inputs() {
        assert_eq!(count_over(&[], 5), 0);
        assert!(tag_all(&[], "x").is_empty());
        assert!(running_total(&[]).is_empty());
    }
}
