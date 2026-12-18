#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_best() {
        assert_eq!(best_hour(&[3, 9, 4]), Some((1, 9)));
    }

    #[test]
    fn first_on_tie() {
        assert_eq!(best_hour(&[5, 2, 5]), Some((0, 5)));
    }

    #[test]
    fn no_hours() {
        assert_eq!(best_hour(&[]), None);
    }

    #[test]
    fn adds_total() {
        assert_eq!(total(&[3, 9, 4]), 16);
        assert_eq!(total(&[]), 0);
    }
}
