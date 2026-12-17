#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_average() {
        assert_eq!(average(10, 20, 30), 20.0);
    }

    #[test]
    fn keeps_decimals() {
        assert!((average(1, 2, 2) - 5.0 / 3.0).abs() < 1e-9);
    }
}
