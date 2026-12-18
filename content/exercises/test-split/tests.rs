#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_evenly() {
        assert_eq!(split_loot(12, 4), (3, 0));
        assert_eq!(split_loot(10, 3), (3, 1));
    }

    #[test]
    #[should_panic(expected = "no crew")]
    fn empty_crew_panics() {
        split_loot(10, 0);
    }

    #[test]
    fn try_split_returns_err() {
        assert_eq!(try_split(10, 0), Err(String::from("no crew to share with")));
        assert_eq!(try_split(7, 2), Ok((3, 1)));
    }

    #[test]
    fn parses_loot() -> Result<(), String> {
        let (share, left) = parse_loot(" 20 / 6 ")?;
        assert_eq!((share, left), (3, 2));
        Ok(())
    }

    #[test]
    fn rejects_bad_loot() {
        assert_eq!(parse_loot("lots"), Err(String::from("bad loot: lots")));
        assert_eq!(parse_loot("x/2"), Err(String::from("bad loot: x/2")));
        assert_eq!(parse_loot("9/0"), Err(String::from("no crew to share with")));
    }
}
