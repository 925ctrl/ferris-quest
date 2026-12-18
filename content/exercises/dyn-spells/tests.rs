#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Vec<Box<dyn Spell>> {
        vec![Box::new(Fireball), Box::new(Frost { power: 5 }), Box::new(Frost { power: 20 })]
    }

    #[test]
    fn spells_work() {
        assert_eq!(Fireball.damage(), 30);
        assert_eq!(Frost { power: 7 }.damage(), 14);
    }

    #[test]
    fn learns_spells() {
        assert_eq!(learn("fire").unwrap().name(), "fireball");
        assert_eq!(learn("ice").unwrap().damage(), 20);
        assert!(learn("mud").is_none());
    }

    #[test]
    fn totals_mixed_book() {
        assert_eq!(total_damage(&book()), 80);
    }

    #[test]
    fn finds_strongest() {
        assert_eq!(strongest(&book()), Some(String::from("frost")));
        let tie: Vec<Box<dyn Spell>> = vec![Box::new(Fireball), Box::new(Frost { power: 15 })];
        assert_eq!(strongest(&tie), Some(String::from("fireball")));
    }

    #[test]
    fn empty_book() {
        let empty: Vec<Box<dyn Spell>> = Vec::new();
        assert_eq!(total_damage(&empty), 0);
        assert_eq!(strongest(&empty), None);
    }
}
