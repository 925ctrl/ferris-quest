#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    #[test]
    fn builds_map() {
        let map = hashmap! { "gold" => 3, "silver" => 5 };
        assert_eq!(map.len(), 2);
        assert_eq!(map["gold"], 3);
        assert_eq!(map["silver"], 5);
    }

    #[test]
    fn empty_map() {
        let map: HashMap<&str, u32> = hashmap! {};
        assert!(map.is_empty());
    }

    #[test]
    fn trailing_comma() {
        let map = hashmap! {
            1 => "one",
            2 => "two",
        };
        assert_eq!(map[&2], "two");
    }

    #[test]
    fn sums_values() {
        assert_eq!(sum!(1, 2, 3), 6);
        assert_eq!(sum!(5), 5);
    }

    #[test]
    fn sum_of_nothing() {
        let total: i32 = sum!();
        assert_eq!(total, 0);
    }
}
