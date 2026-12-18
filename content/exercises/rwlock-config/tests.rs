#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_and_gets() {
        let config = Config::new();
        config.set("gate", "closed");
        assert_eq!(config.get("gate"), Some(String::from("closed")));
        assert_eq!(config.get("moat"), None);
    }

    #[test]
    fn counts_reads_and_writes() {
        let config = Config::new();
        config.set("gate", "closed");
        config.set("gate", "open");
        config.get("gate");
        config.get("gate");
        config.get("moat");
        assert_eq!(config.writes(), 2);
        assert_eq!(config.reads(), 3);
    }

    #[test]
    fn storm_counts_found() {
        let config = Config::new();
        config.set("gate", "closed");
        config.set("bridge", "down");
        assert_eq!(read_storm(&config, &["gate", "bridge", "moat"], 5), 10);
        assert_eq!(config.reads(), 15);
    }

    #[test]
    fn writes_from_threads() {
        let config = Config::new();
        thread::scope(|s| {
            for i in 0..8 {
                let config = &config;
                s.spawn(move || config.set(&format!("tower-{i}"), "lit"));
            }
        });
        assert_eq!(config.writes(), 8);
        let keys: Vec<String> = (0..8).map(|i| format!("tower-{i}")).collect();
        let keys: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
        assert_eq!(read_storm(&config, &keys, 1), 8);
    }
}
