#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn water_freezes() {
        assert!(close(to_celsius(32.0), 0.0));
    }

    #[test]
    fn water_boils() {
        assert!(close(to_celsius(212.0), 100.0));
    }

    #[test]
    fn same_number() {
        assert!(close(to_celsius(-40.0), -40.0));
    }

    #[test]
    fn keeps_decimals() {
        assert!(close(to_celsius(100.0), 340.0 / 9.0));
    }
}
