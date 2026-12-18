#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_config() {
        let text = "# summit server\nname = peak\n\nport= 7000\n  workers =8\ncolor = blue\n";
        let config = parse_config(text).unwrap();
        assert_eq!(config, Config { name: "peak".to_string(), port: 7000, workers: 8 });
    }

    #[test]
    fn reports_bad_line() {
        let err = parse_config("name = a\nport = 1\noops\nworkers = 2").unwrap_err();
        assert!(matches!(err, ConfigError::BadLine(3)));
        assert_eq!(err.to_string(), "line 3: expected key = value");
    }

    #[test]
    fn reports_missing_key() {
        let err = parse_config("name = a\nworkers = 2").unwrap_err();
        assert!(matches!(err, ConfigError::Missing("port")));
        assert_eq!(err.to_string(), "missing key port");
    }

    #[test]
    fn reports_bad_number() {
        let err = parse_config("name = a\nport = 99999\nworkers = 2").unwrap_err();
        assert!(matches!(&err, ConfigError::BadNumber { key, .. } if key == "port"));
        assert_eq!(err.to_string(), "port is not a valid number");
    }

    #[test]
    fn chains_source() {
        let err = parse_config("name = a\nport = 1\nworkers = many").unwrap_err();
        let cause = err.source().expect("BadNumber has a source");
        assert_eq!(cause.to_string(), "invalid digit found in string");
        assert!(ConfigError::Missing("name").source().is_none());
        assert!(ConfigError::BadLine(1).source().is_none());
    }
}
