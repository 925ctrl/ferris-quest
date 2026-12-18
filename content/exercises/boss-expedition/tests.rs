#[cfg(test)]
mod tests {
    use super::*;

    fn expedition(guide: &str, boats: u32, lanterns: u32) -> Expedition {
        Expedition { guide: guide.to_string(), boats, lanterns }
    }

    #[test]
    fn parses_scroll() {
        let scroll = "# expedition to the heart of the swamp\nguide = Ferris\nboats = 2\nlanterns = 5\n";
        assert_eq!(parse_expedition(scroll), Ok(expedition("Ferris", 2, 5)));
    }

    #[test]
    fn trims_and_skips() {
        let scroll = "\n   lanterns=1\n\n  # a comment\n guide   =   Ana Rana  \nboats= 0";
        assert_eq!(parse_expedition(scroll), Ok(expedition("Ana Rana", 0, 1)));
    }

    #[test]
    fn bad_line_number() {
        assert_eq!(parse_expedition("# hi\nguide = Ana\nboats 2"), Err(ConfigError::BadLine(3)));
    }

    #[test]
    fn unknown_key() {
        assert_eq!(parse_expedition("cat = 1"), Err(ConfigError::UnknownKey("cat".to_string())));
    }

    #[test]
    fn bad_number() {
        assert!(matches!(parse_expedition("boats = two"), Err(ConfigError::BadNumber(_))));
        let e = "two".parse::<u32>().unwrap_err();
        assert_eq!(ConfigError::from(e.clone()), ConfigError::BadNumber(e));
    }

    #[test]
    fn missing_key() {
        assert_eq!(
            parse_expedition("guide = Ana\nlanterns = 3"),
            Err(ConfigError::Missing("boats".to_string()))
        );
        assert_eq!(parse_expedition(""), Err(ConfigError::Missing("guide".to_string())));
    }

    #[test]
    fn readable_messages() {
        assert_eq!(ConfigError::BadLine(3).to_string(), "line 3: expected key = value");
        assert_eq!(ConfigError::UnknownKey("cat".to_string()).to_string(), "unknown key: cat");
        let e = "two".parse::<u32>().unwrap_err();
        assert_eq!(ConfigError::BadNumber(e).to_string(), "bad number: invalid digit found in string");
        assert_eq!(ConfigError::Missing("boats".to_string()).to_string(), "missing key: boats");
    }
}
