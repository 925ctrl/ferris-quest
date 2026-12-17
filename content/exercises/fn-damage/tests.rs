#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_hit() {
        assert_eq!(damage(5, 3), 16);
    }

    #[test]
    fn zero_multiplier() {
        assert_eq!(damage(7, 0), 1);
    }
}
