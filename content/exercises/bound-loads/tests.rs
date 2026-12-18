#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_chests() {
        assert_eq!(total_weight(&[Chest { kg: 3 }, Chest { kg: 9 }]), 12);
    }

    #[test]
    fn totals_barrels() {
        assert_eq!(total_weight(&[Barrel { liters: 10 }]), 15);
    }

    #[test]
    fn finds_heaviest() {
        let chests = [Chest { kg: 3 }, Chest { kg: 9 }, Chest { kg: 9 }];
        let best = heaviest(&chests).unwrap();
        assert_eq!(best, &Chest { kg: 9 });
        assert!(std::ptr::eq(best, &chests[1]));
    }

    #[test]
    fn heaviest_of_none() {
        let empty: [Chest; 0] = [];
        assert_eq!(heaviest(&empty), None);
    }

    #[test]
    fn compares_mixed() {
        assert!(heavier(&Chest { kg: 10 }, &Barrel { liters: 4 }));
        assert!(!heavier(&Barrel { liters: 4 }, &Chest { kg: 10 }));
    }
}
