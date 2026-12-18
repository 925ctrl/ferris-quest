#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_evenly() {
        assert_eq!(share(10, 3), Some(3));
    }

    #[test]
    fn nobody_to_share_with() {
        assert_eq!(share(10, 0), None);
    }

    #[test]
    fn opens_full_bottle() {
        assert_eq!(open(Some("tea")), "tea");
    }

    #[test]
    #[should_panic(expected = "the bottle is empty")]
    fn empty_bottle_panics() {
        open(None);
    }
}
