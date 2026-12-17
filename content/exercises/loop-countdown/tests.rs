#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_four() {
        assert_eq!(countdown_sum(4), 10);
    }

    #[test]
    fn sums_hundred() {
        assert_eq!(countdown_sum(100), 5050);
    }

    #[test]
    fn zero_is_zero() {
        assert_eq!(countdown_sum(0), 0);
    }
}
