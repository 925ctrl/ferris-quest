#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_rank() {
        assert_eq!(rank(95), "gold");
        assert_eq!(rank(90), "gold");
    }

    #[test]
    fn silver_rank() {
        assert_eq!(rank(75), "silver");
        assert_eq!(rank(50), "silver");
    }

    #[test]
    fn bronze_rank() {
        assert_eq!(rank(49), "bronze");
        assert_eq!(rank(0), "bronze");
    }
}
