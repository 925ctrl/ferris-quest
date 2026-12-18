#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_is_empty() {
        let silo = Silo::new(100);
        assert_eq!(silo.capacity, 100);
        assert_eq!(silo.grain, 0);
    }

    #[test]
    fn fill_adds() {
        let mut silo = Silo::new(100);
        silo.fill(30);
        silo.fill(20);
        assert_eq!(silo.grain, 50);
    }

    #[test]
    fn fill_stops_at_capacity() {
        let mut silo = Silo::new(100);
        silo.fill(80);
        silo.fill(50);
        assert_eq!(silo.grain, 100);
    }

    #[test]
    fn knows_when_full() {
        let mut silo = Silo::new(100);
        silo.fill(99);
        assert!(!silo.is_full());
        silo.fill(1);
        assert!(silo.is_full());
    }
}
