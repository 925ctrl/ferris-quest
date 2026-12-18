#[cfg(test)]
mod tests {
    use super::*;

    const PANTRY: [(&str, u32); 3] = [("flour", 5), ("egg", 2), ("milk", 1)];

    #[test]
    fn fetches_amounts() {
        assert_eq!(block_on(fetch("flour", &PANTRY)), Some(5));
        assert_eq!(block_on(fetch("salt", &PANTRY)), None);
    }

    #[test]
    fn checks_recipe() {
        assert!(block_on(can_cook(&[("flour", 2), ("egg", 1)], &PANTRY)));
        assert!(!block_on(can_cook(&[("flour", 9)], &PANTRY)));
    }

    #[test]
    fn missing_ingredient() {
        assert!(!block_on(can_cook(&[("egg", 1), ("sugar", 1)], &PANTRY)));
    }

    #[test]
    fn lists_cookable() {
        let recipes = vec![
            ("bread", vec![("flour", 3)]),
            ("cake", vec![("flour", 2), ("sugar", 1)]),
            ("omelette", vec![("egg", 2), ("milk", 1)]),
        ];
        assert_eq!(block_on(cookable(&recipes, &PANTRY)), vec!["bread", "omelette"]);
    }
}
