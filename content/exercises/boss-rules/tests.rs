#[cfg(test)]
mod tests {
    use super::*;

    fn ferry_rules() -> Rules {
        let mut rules = Rules::new();
        rules.add("light", at_most(20));
        rules.add("heavy", at_least(3));
        let forbidden = 13;
        rules.add("unlucky", move |w| w != forbidden);
        rules
    }

    #[test]
    fn no_rules_pass() {
        let rules = Rules::new();
        assert!(rules.passes(999));
        assert!(rules.broken(999).is_empty());
    }

    #[test]
    fn makes_limits() {
        let most = at_most(10);
        let least = at_least(3);
        assert!(most(10) && !most(11));
        assert!(least(3) && !least(2));
    }

    #[test]
    fn lists_broken_rules() {
        let rules = ferry_rules();
        assert_eq!(rules.broken(13), vec!["unlucky"]);
        assert_eq!(rules.broken(1), vec!["heavy"]);
        assert!(rules.passes(8));
        assert!(!rules.passes(40));
    }

    #[test]
    fn captures_values() {
        let mut rules = Rules::new();
        let mut max = 5;
        rules.add("small", move |w| w <= max);
        max = 100;
        assert!(!rules.passes(50));
        assert_eq!(max, 100);
    }

    #[test]
    fn loads_cargo() {
        let rules = ferry_rules();
        assert_eq!(load(&rules, &[5, 13, 1, 40, 8]), (vec![5, 8], vec![13, 1, 40]));
    }
}
