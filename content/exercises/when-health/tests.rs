#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_valid() {
        let h = Health::new(7, 10).unwrap();
        assert_eq!(h.points(), 7);
        assert!(!h.is_dead());
    }

    #[test]
    fn rejects_zero_max() {
        assert_eq!(Health::new(0, 0), Err("max must be positive".to_string()));
    }

    #[test]
    fn rejects_over_max() {
        assert_eq!(Health::new(12, 10), Err("12 is over the max of 10".to_string()));
    }

    #[test]
    fn damage_stops_at_zero() {
        let mut h = Health::new(7, 10).unwrap();
        h.damage(3);
        assert_eq!(h.points(), 4);
        h.damage(50);
        assert_eq!(h.points(), 0);
        assert!(h.is_dead());
    }

    #[test]
    fn heal_stops_at_max() {
        let mut h = Health::new(7, 10).unwrap();
        h.heal(2);
        assert_eq!(h.points(), 9);
        h.heal(50);
        assert_eq!(h.points(), 10);
    }
}
