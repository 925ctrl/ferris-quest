#[cfg(test)]
mod tests {
    use super::*;

    fn sword(name: &str, damage: u32) -> Sword {
        Sword { name: name.to_string(), damage }
    }

    fn gem(name: &str, carats: u32) -> Gem {
        Gem { name: name.to_string(), carats }
    }

    #[test]
    fn starts_empty() {
        let bag: Bag<Sword> = Bag::new(10);
        assert_eq!(bag.total_weight(), 0);
        assert_eq!(bag.total_value(), 0);
        assert!(bag.most_valuable().is_none());
    }

    #[test]
    fn adds_items() {
        let mut bag = Bag::new(12);
        assert_eq!(bag.add(sword("Brisa", 3)), Ok(()));
        assert_eq!(bag.add(sword("Trueno", 8)), Ok(()));
        assert_eq!(bag.total_weight(), 10);
        assert_eq!(bag.total_value(), 110);
    }

    #[test]
    fn rejects_heavy_item() {
        let mut bag = Bag::new(12);
        assert_eq!(bag.add(sword("Brisa", 3)), Ok(()));
        assert_eq!(bag.add(sword("Trueno", 8)), Ok(()));
        assert_eq!(bag.add(sword("Roca", 1)), Err(sword("Roca", 1)));
        assert_eq!(bag.total_weight(), 10);
        assert_eq!(bag.names(), vec!["Brisa", "Trueno"]);
    }

    #[test]
    fn works_with_gems() {
        let mut bag = Bag::new(3);
        assert_eq!(bag.add(gem("Ruby", 2)), Ok(()));
        assert_eq!(bag.add(gem("Emerald", 4)), Ok(()));
        assert_eq!(bag.add(gem("Topaz", 4)), Ok(()));
        assert_eq!(bag.add(gem("Opal", 9)), Err(gem("Opal", 9)));
        assert_eq!(bag.total_value(), 500);
        assert_eq!(bag.most_valuable(), Some(&gem("Emerald", 4)));
    }

    #[test]
    fn finds_by_name() {
        let mut bag = Bag::new(5);
        assert_eq!(bag.add(gem("Ruby", 2)), Ok(()));
        assert_eq!(bag.find("Ruby"), Some(&gem("Ruby", 2)));
        assert_eq!(bag.find("Opal"), None);
    }

    #[test]
    fn sorted_names() {
        let mut bag = Bag::new(5);
        for name in ["Topaz", "Amber", "Ruby"] {
            assert_eq!(bag.add(gem(name, 1)), Ok(()));
        }
        assert_eq!(bag.names(), vec!["Amber", "Ruby", "Topaz"]);
    }
}
