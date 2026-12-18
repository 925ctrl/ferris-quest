#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_gold() {
        assert_eq!(Gold(3) + Gold(4), Gold(7));
    }

    #[test]
    fn compares_gold() {
        assert!(Gold(2) < Gold(5));
    }

    #[test]
    fn copies_gold() {
        let a = Gold(1);
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn shows_gold() {
        assert_eq!(Gold(12).to_string(), "12 gold");
    }

    #[test]
    fn defaults_to_zero() {
        assert_eq!(Gold::default(), Gold(0));
    }

    #[test]
    fn totals_purses() {
        assert_eq!(total(&[Gold(1), Gold(2), Gold(3)]), Gold(6));
        assert_eq!(total(&[]), Gold(0));
    }
}
