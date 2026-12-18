#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn clones_share_accounts() {
        let bank = Bank::new();
        let teller = bank.clone();
        teller.open("Ana", 10);
        assert_eq!(bank.balance("Ana"), Some(10));
        assert_eq!(bank.balance("Leo"), None);
    }

    #[test]
    fn deposits() {
        let bank = Bank::new();
        bank.open("Ana", 10);
        assert_eq!(bank.deposit("Ana", 5), Ok(15));
        assert_eq!(bank.deposit("Zed", 5), Err(String::from("no account: Zed")));
    }

    #[test]
    fn counts_owners() {
        let bank = Bank::new();
        assert_eq!(bank.owners(), 1);
        let teller = bank.clone();
        assert_eq!(teller.owners(), 2);
    }

    #[test]
    fn pays_from_threads() {
        let bank = Bank::new();
        bank.open("Ana", 0);
        bank.open("Leo", 0);
        assert_eq!(payday(&bank, names(&["Ana", "Leo", "Ana", "Zed"]), 7), 1);
        assert_eq!(bank.balance("Ana"), Some(14));
        assert_eq!(bank.balance("Leo"), Some(7));
    }

    #[test]
    fn threads_release_clones() {
        let bank = Bank::new();
        bank.open("Ana", 0);
        let many: Vec<String> = (0..50).map(|_| String::from("Ana")).collect();
        assert_eq!(payday(&bank, many, 1), 0);
        assert_eq!(bank.balance("Ana"), Some(50));
        assert_eq!(bank.owners(), 1);
    }
}
