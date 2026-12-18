#[cfg(test)]
mod tests {
    use super::bank::*;

    #[test]
    fn opens_account() {
        let acc = Account::open("Ana", 10);
        assert_eq!(acc.owner, "Ana");
        assert_eq!(acc.balance(), 10);
        assert!(acc.history().is_empty());
    }

    #[test]
    fn deposits_and_withdraws() {
        let mut acc = Account::open("Ana", 10);
        acc.deposit(5);
        assert_eq!(acc.withdraw(12), Ok(3));
        assert_eq!(acc.balance(), 3);
        assert_eq!(acc.history(), ["+5", "-12"]);
    }

    #[test]
    fn refuses_overdraw() {
        let mut acc = Account::open("Leo", 3);
        assert_eq!(acc.withdraw(4), Err(String::from("insufficient funds: 3")));
        assert_eq!(acc.balance(), 3);
        assert!(acc.history().is_empty());
    }

    #[test]
    fn transfers_with_fee() {
        let mut ana = Account::open("Ana", 10);
        let mut leo = Account::open("Leo", 0);
        assert_eq!(transfer(&mut ana, &mut leo, 5), Ok(()));
        assert_eq!(ana.balance(), 4);
        assert_eq!(leo.balance(), 5);
    }

    #[test]
    fn failed_transfer_changes_nothing() {
        let mut ana = Account::open("Ana", 10);
        let mut leo = Account::open("Leo", 2);
        assert_eq!(transfer(&mut ana, &mut leo, 10), Err(String::from("insufficient funds: 10")));
        assert_eq!(ana.balance(), 10);
        assert_eq!(leo.balance(), 2);
        assert!(ana.history().is_empty() && leo.history().is_empty());
    }
}
