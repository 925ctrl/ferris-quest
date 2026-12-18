#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Vec<Member<'static>> {
        vec![("app", vec!["net", "common"]), ("net", vec!["common"]), ("common", vec![])]
    }

    #[test]
    fn builds_independent_in_order() {
        let members = vec![("b", vec![]), ("a", vec![]), ("c", vec![])];
        assert_eq!(build_order(&members), Ok(vec!["b".to_string(), "a".to_string(), "c".to_string()]));
    }

    #[test]
    fn dependencies_first() {
        assert_eq!(build_order(&game()), Ok(vec!["common".to_string(), "net".to_string(), "app".to_string()]));
    }

    #[test]
    fn ignores_external_crates() {
        let members = vec![("web", vec!["serde", "core"]), ("core", vec!["serde"])];
        assert_eq!(build_order(&members), Ok(vec!["core".to_string(), "web".to_string()]));
    }

    #[test]
    fn detects_cycles() {
        let members = vec![("a", vec!["b"]), ("b", vec!["a"]), ("c", vec![])];
        assert_eq!(build_order(&members), Err(String::from("cycle: a, b")));
    }

    #[test]
    fn finds_dependents() {
        assert_eq!(dependents(&game(), "common"), vec!["app", "net"]);
        assert!(dependents(&game(), "app").is_empty());
    }
}
