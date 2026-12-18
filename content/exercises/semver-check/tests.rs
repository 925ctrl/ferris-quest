#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        parse(text).expect("a valid version")
    }

    #[test]
    fn parses_versions() {
        assert_eq!(parse("1.4.2"), Some(Version { major: 1, minor: 4, patch: 2 }));
        assert_eq!(parse("0.10.0"), Some(Version { major: 0, minor: 10, patch: 0 }));
    }

    #[test]
    fn rejects_bad_text() {
        for bad in ["1.4", "1.4.2.0", "1.x.2", ""] {
            assert_eq!(parse(bad), None, "{bad:?} should not parse");
        }
    }

    #[test]
    fn caret_from_one() {
        let req = v("1.4.2");
        for ok in ["1.4.2", "1.4.9", "1.7.0"] {
            assert!(matches(req, v(ok)), "{ok} should match");
        }
        for no in ["1.4.1", "2.0.0", "0.9.9"] {
            assert!(!matches(req, v(no)), "{no} should not match");
        }
    }

    #[test]
    fn caret_below_one() {
        assert!(matches(v("0.9.1"), v("0.9.5")));
        assert!(!matches(v("0.9.1"), v("0.10.0")));
        assert!(!matches(v("0.9.1"), v("0.9.0")));
        assert!(matches(v("0.0.3"), v("0.0.3")));
        assert!(!matches(v("0.0.3"), v("0.0.4")));
    }

    #[test]
    fn picks_newest() {
        let available = [v("1.3.0"), v("1.5.1"), v("2.0.0"), v("1.4.7")];
        assert_eq!(newest(v("1.4.2"), &available), Some(v("1.5.1")));
        assert_eq!(newest(v("3.0.0"), &available), None);
    }
}
