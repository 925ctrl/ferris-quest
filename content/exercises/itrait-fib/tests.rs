#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_up() {
        let v: Vec<u64> = Steps::new(2, 11, 3).collect();
        assert_eq!(v, vec![2, 5, 8]);
    }

    #[test]
    fn steps_edge_cases() {
        assert_eq!(Steps::new(5, 5, 1).count(), 0);
        assert_eq!(Steps::new(0, 10, 0).count(), 0);
    }

    #[test]
    fn fib_start() {
        let v: Vec<u64> = Fib::new().take(7).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8]);
    }

    #[test]
    fn fib_with_adapters() {
        let v: Vec<u64> = Fib::new().filter(|n| n % 2 == 0).take(4).collect();
        assert_eq!(v, vec![0, 2, 8, 34]);
    }
}
