#[cfg(test)]
mod tests {
    use super::*;

    fn ana() -> Knight {
        Knight { name: String::from("Ana"), level: 3 }
    }

    #[test]
    fn knight_basics() {
        assert_eq!(ana().power(), 30);
        assert_eq!(ana().title(), "Ana (30)");
    }

    #[test]
    fn knight_uses_default() {
        assert!(ana().can_stop(30));
        assert!(!ana().can_stop(31));
    }

    #[test]
    fn golem_basics() {
        assert_eq!(Golem.power(), 50);
        assert_eq!(Golem.title(), "Golem (50)");
    }

    #[test]
    fn golem_overrides() {
        assert!(Golem.can_stop(99));
        assert!(!Golem.can_stop(100));
    }
}
