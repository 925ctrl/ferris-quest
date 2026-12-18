#[cfg(test)]
mod tests {
    use super::kitchen;

    fn stock(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn takes_from_stock() {
        let mut s = stock(&["milk", "egg", "egg"]);
        assert_eq!(kitchen::take("egg", &mut s), Some(String::from("egg")));
        assert_eq!(s, stock(&["milk", "egg"]));
    }

    #[test]
    fn missing_item_is_none() {
        let mut s = stock(&["milk"]);
        assert_eq!(kitchen::take("salt", &mut s), None);
        assert_eq!(s, stock(&["milk"]));
    }

    #[test]
    fn cooks() {
        assert_eq!(kitchen::cook("rice"), "cooked rice");
    }

    #[test]
    fn follows_recipe() {
        let mut s = stock(&["milk", "egg", "salt"]);
        assert_eq!(kitchen::recipe(&["egg", "milk"], &mut s), Ok(stock(&["cooked egg", "cooked milk"])));
        assert_eq!(s, stock(&["salt"]));
    }

    #[test]
    fn failed_recipe_keeps_stock() {
        let mut s = stock(&["egg", "milk"]);
        assert_eq!(kitchen::recipe(&["egg", "egg"], &mut s), Err(String::from("missing egg")));
        assert_eq!(s, stock(&["egg", "milk"]));
    }
}
