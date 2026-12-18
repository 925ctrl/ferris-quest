#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plants_with_label() {
        assert_eq!(garden::beds::plant("tomato"), "[tomato] planted");
    }

    #[test]
    fn plants_all() {
        assert_eq!(garden::beds::plant_all(&["bean", "pea"]), vec!["[bean] planted", "[pea] planted"]);
    }

    #[test]
    fn waters() {
        assert_eq!(garden::tools::water("mint"), "[mint] watered");
    }

    #[test]
    fn tends() {
        assert_eq!(garden::tools::tend("corn"), vec!["[corn] planted", "[corn] watered"]);
    }

    #[test]
    fn morning_routine() {
        assert_eq!(morning(&["a", "b"]), vec!["[a] planted", "[a] watered", "[b] planted", "[b] watered"]);
        assert!(morning(&[]).is_empty());
    }
}
