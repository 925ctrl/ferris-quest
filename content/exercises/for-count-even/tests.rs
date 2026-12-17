#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_to_ten() {
        assert_eq!(count_even(10), 5);
    }

    #[test]
    fn odd_limit() {
        assert_eq!(count_even(7), 3);
    }

    #[test]
    fn nothing_below_two() {
        assert_eq!(count_even(1), 0);
        assert_eq!(count_even(0), 0);
    }
}
