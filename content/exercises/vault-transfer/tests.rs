#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn moves_gold() {
        let vaults = Vaults::new(&[100, 50]);
        assert_eq!(vaults.transfer(0, 1, 30), Ok(()));
        assert_eq!(vaults.balance(0), Some(70));
        assert_eq!(vaults.balance(1), Some(80));
        assert_eq!(vaults.balance(2), None);
    }

    #[test]
    fn reports_errors() {
        let vaults = Vaults::new(&[10, 20]);
        assert_eq!(vaults.transfer(0, 5, 1), Err(String::from("no vault: 5")));
        assert_eq!(vaults.transfer(7, 5, 1), Err(String::from("no vault: 7")));
        assert_eq!(vaults.transfer(1, 1, 1), Err(String::from("same vault")));
        assert_eq!(vaults.transfer(0, 1, 11), Err(String::from("not enough gold in 0")));
        assert_eq!((vaults.balance(0), vaults.balance(1)), (Some(10), Some(20)));
    }

    #[test]
    fn opposite_transfers_finish() {
        let vaults = Vaults::new(&[5000, 5000]);
        thread::scope(|s| {
            s.spawn(|| (0..2000).for_each(|_| vaults.transfer(0, 1, 1).unwrap()));
            s.spawn(|| (0..2000).for_each(|_| vaults.transfer(1, 0, 1).unwrap()));
        });
        assert_eq!(vaults.total(), 10000);
        assert_eq!(vaults.balance(0), Some(5000));
    }

    #[test]
    fn many_vaults_keep_total() {
        let vaults = Vaults::new(&[3000, 3000, 3000]);
        thread::scope(|s| {
            for t in 0..6 {
                let vaults = &vaults;
                s.spawn(move || {
                    for _ in 0..500 {
                        let from = t % 3;
                        let to = if t < 3 { (t + 1) % 3 } else { (t + 2) % 3 };
                        vaults.transfer(from, to, 1).unwrap();
                    }
                });
            }
        });
        assert_eq!(vaults.total(), 9000);
    }
}
