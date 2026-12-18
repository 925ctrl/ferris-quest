#[cfg(test)]
mod tests {
    use super::*;

    fn new_log() -> Rc<RefCell<Vec<String>>> {
        Rc::new(RefCell::new(Vec::new()))
    }

    const STOPS: [&str; 3] = ["Mill", "Bridge", "Lake"];

    #[test]
    fn bounces_between_ends() {
        let log = new_log();
        let trips: Vec<String> = Ferry::new(&STOPS, &log).take(6).collect();
        assert_eq!(trips, vec!["Mill", "Bridge", "Lake", "Bridge", "Mill", "Bridge"]);
    }

    #[test]
    fn single_and_no_stops() {
        let log = new_log();
        let trips: Vec<String> = Ferry::new(&["Dock"], &log).take(3).collect();
        assert_eq!(trips, vec!["Dock", "Dock", "Dock"]);
        let mut empty = Ferry::new(&[], &log);
        assert_eq!(empty.next(), None);
        assert_eq!(log.borrow().len(), 3);
    }

    #[test]
    fn logs_arrivals() {
        let log = new_log();
        let mut ferry = Ferry::new(&STOPS, &log);
        for _ in 0..4 {
            ferry.next();
        }
        assert_eq!(*log.borrow(), vec!["Mill", "Bridge", "Lake", "Bridge"]);
    }

    #[test]
    fn shares_log() {
        let log = new_log();
        let mut a = Ferry::new(&STOPS, &log);
        let mut b = Ferry::new(&["Lake", "Reeds"], &log);
        a.next();
        b.next();
        a.next();
        assert_eq!(*log.borrow(), vec!["Mill", "Lake", "Bridge"]);
        assert_eq!(Rc::strong_count(&log), 3);
    }

    #[test]
    fn counts_visits() {
        let log = new_log();
        let _trips: Vec<String> = Ferry::new(&STOPS, &log).take(6).collect();
        assert_eq!(visits(&log, "Bridge"), 3);
        assert_eq!(visits(&log, "Lake"), 1);
        assert_eq!(visits(&log, "Sea"), 0);
    }
}
