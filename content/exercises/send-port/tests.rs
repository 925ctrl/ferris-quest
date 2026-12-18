#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_in_order() {
        let log = GuardLog::new();
        log.record("Ana", "gate shut");
        log.record("Leo", "torch lit");
        assert_eq!(log.entries(), vec!["Ana: gate shut", "Leo: torch lit"]);
    }

    #[test]
    fn clones_share_entries() {
        let log = GuardLog::new();
        let copy = log.clone();
        thread::spawn(move || copy.record("Mia", "owl seen")).join().unwrap();
        assert_eq!(log.entries(), vec!["Mia: owl seen"]);
    }

    #[test]
    fn night_watch_rounds() {
        let log = GuardLog::new();
        night_watch(&log, &["Ana", "Leo", "Mia"], 4);
        assert_eq!(log.entries().len(), 12);
        for guard in ["Ana", "Leo", "Mia"] {
            assert_eq!(log.count_for(guard), 4);
        }
    }

    #[test]
    fn rounds_in_order_per_guard() {
        let log = GuardLog::new();
        night_watch(&log, &["Ana", "Leo"], 3);
        let ana: Vec<String> = log.entries().into_iter().filter(|e| e.starts_with("Ana")).collect();
        assert_eq!(ana, vec!["Ana: round 1", "Ana: round 2", "Ana: round 3"]);
    }
}
