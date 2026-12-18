#[cfg(test)]
mod tests {
    use super::toolbox::{self, Chest, Part};

    fn part(name: &str, weight: u32) -> Part {
        Part::new(name, weight).expect("a valid part")
    }

    #[test]
    fn validates_parts() {
        let bolt = part("bolt", 5);
        assert_eq!(bolt.name, "bolt");
        assert_eq!(bolt.weight(), 5);
        assert_eq!(Part::new("dust", 0), Err(String::from("bad weight: 0")));
        assert_eq!(Part::new("anvil", 101), Err(String::from("bad weight: 101")));
    }

    #[test]
    fn chest_tracks_room() {
        let mut chest = Chest::new(10);
        assert_eq!(chest.add(part("nut", 4)), Ok(()));
        assert_eq!(chest.load(), 4);
        assert_eq!(chest.room(), 6);
        assert_eq!(chest.names(), vec!["nut"]);
    }

    #[test]
    fn full_chest_returns_part() {
        let mut chest = Chest::new(10);
        chest.add(part("nut", 4)).unwrap();
        assert_eq!(chest.add(part("saw", 7)), Err(part("saw", 7)));
        assert_eq!(chest.load(), 4);
        assert_eq!(chest.names(), vec!["nut"]);
    }

    #[test]
    fn packs_first_fit() {
        let parts = vec![part("a", 5), part("b", 7), part("c", 4), part("d", 3)];
        let chests = toolbox::pack(parts, 10).expect("everything fits");
        let names: Vec<Vec<&str>> = chests.iter().map(|c| c.names()).collect();
        assert_eq!(names, vec![vec!["a", "c"], vec!["b", "d"]]);
        assert!(toolbox::pack(Vec::new(), 10).unwrap().is_empty());
    }

    #[test]
    fn rejects_too_heavy() {
        let parts = vec![part("nut", 2), part("anvil", 12)];
        assert_eq!(toolbox::pack(parts, 10).map(|c| c.len()), Err(String::from("too heavy: anvil")));
    }
}
