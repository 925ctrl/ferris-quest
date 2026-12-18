#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tallies_votes() {
        let counts = tally(&["ana", "leo", "ana", "mia", "ana"], 2);
        assert_eq!(counts.get("ana"), Some(&3));
        assert_eq!(counts.get("leo"), Some(&1));
        assert_eq!(counts.get("mia"), Some(&1));
        assert_eq!(counts.len(), 3);
    }

    #[test]
    fn tally_many_workers() {
        let names = ["ana", "leo", "mia", "eva"];
        let votes: Vec<&str> = (0..1000).map(|i| names[i % 4]).collect();
        assert_eq!(tally(&votes, 8), tally(&votes, 1));
        assert_eq!(tally(&votes, 8).get("eva"), Some(&250));
    }

    #[test]
    fn no_votes() {
        assert!(tally(&[], 4).is_empty());
    }

    #[test]
    fn armory_from_threads() {
        let armory = Armory::new();
        thread::scope(|s| {
            for t in 0..4 {
                let armory = &armory;
                s.spawn(move || {
                    for i in 0..25 {
                        armory.store(&format!("sword-{t}-{i}"));
                    }
                });
            }
        });
        assert_eq!(armory.count(), 100);
    }

    #[test]
    fn armory_takes_last() {
        let armory = Armory::new();
        armory.store("bow");
        armory.store("axe");
        assert_eq!(armory.take(), Some(String::from("axe")));
        assert_eq!(armory.take(), Some(String::from("bow")));
        assert_eq!(armory.take(), None);
        assert_eq!(armory.count(), 0);
    }
}
