#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_depth() {
        assert_eq!(parse_depth(" 12 "), Ok(12));
    }

    #[test]
    fn explains_bad_depth() {
        assert_eq!(parse_depth(" deep "), Err("not a depth: deep".to_string()));
    }

    #[test]
    fn falls_back_to_zero() {
        assert_eq!(depth_or_zero("8"), 8);
        assert_eq!(depth_or_zero("mud"), 0);
    }

    #[test]
    fn finds_lantern() {
        assert_eq!(find_lantern(&["red", "blue"], "blue"), Ok(1));
    }

    #[test]
    fn explains_missing_lantern() {
        assert_eq!(find_lantern(&["red"], "green"), Err("no lantern called green".to_string()));
    }
}
