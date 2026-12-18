#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_is_small() {
        assert!(size_of::<Message>() <= 16, "Message takes {} bytes", size_of::<Message>());
    }

    #[test]
    fn option_is_free() {
        assert_eq!(size_of::<Option<Message>>(), size_of::<Message>());
    }

    #[test]
    fn reports_still_work() {
        let report = Message::report([1; 512]);
        assert_eq!(report.report_sum(), Some(512));
        assert!(!report.is_ping());
    }

    #[test]
    fn other_variants_still_work() {
        let moved = Message::Move { x: 3, y: -4 };
        assert_eq!(moved.report_sum(), None);
        assert!(!moved.is_ping());
        if let Message::Move { x, y } = moved {
            assert_eq!(x + y, -1);
        }
        assert!(Message::Ping.is_ping());
        assert_eq!(Message::Ping.report_sum(), None);
    }
}
