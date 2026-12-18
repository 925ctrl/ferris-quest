#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_chest() {
        let chest = shared_chest(10);
        assert_eq!(chest.borrow().coins, 10);
        assert!(chest.borrow().log.is_empty());
    }

    #[test]
    fn shares_between_crew() {
        let chest = shared_chest(10);
        let ana = Crew::new("Ana", &chest);
        let leo = Crew::new("Leo", &chest);
        ana.deposit(5);
        assert_eq!(leo.balance(), 15);
        assert_eq!(Rc::strong_count(&chest), 3);
    }

    #[test]
    fn withdraws() {
        let chest = shared_chest(15);
        let leo = Crew::new("Leo", &chest);
        assert_eq!(leo.withdraw(12), Ok(3));
        assert_eq!(chest.borrow().coins, 3);
    }

    #[test]
    fn refuses_overdraw() {
        let chest = shared_chest(3);
        let leo = Crew::new("Leo", &chest);
        assert_eq!(leo.withdraw(4), Err(String::from("not enough coins: 3")));
        assert_eq!(leo.balance(), 3);
        assert!(leo.history().is_empty());
    }

    #[test]
    fn keeps_history() {
        let chest = shared_chest(10);
        let ana = Crew::new("Ana", &chest);
        let leo = Crew::new("Leo", &chest);
        ana.deposit(5);
        assert_eq!(leo.withdraw(12), Ok(3));
        assert_eq!(ana.history(), vec!["Ana +5", "Leo -12"]);
    }
}
