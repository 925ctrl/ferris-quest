#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_reports() {
        let scouts = vec![
            (String::from("north"), vec![3, 4]),
            (String::from("east"), vec![10]),
            (String::from("south"), vec![]),
        ];
        assert_eq!(
            scout_reports(scouts),
            vec![(String::from("east"), 10), (String::from("north"), 7), (String::from("south"), 0)]
        );
    }

    #[test]
    fn no_scouts() {
        assert!(scout_reports(Vec::new()).is_empty());
    }

    #[test]
    fn relays_in_order() {
        let words = vec![String::from("gate"), String::from("Tower")];
        assert_eq!(relay(words), vec!["GATE", "TOWER"]);
    }

    #[test]
    fn relays_nothing() {
        assert!(relay(Vec::new()).is_empty());
    }
}
