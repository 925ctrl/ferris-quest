#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_each_group() {
        assert_eq!(sum_each(vec![vec![1, 2], vec![10], vec![]]), vec![3, 10, 0]);
    }

    #[test]
    fn parallel_matches_serial() {
        let numbers: Vec<u64> = (1..=1000).collect();
        assert_eq!(parallel_sum(&numbers, 4), 500500);
        assert_eq!(parallel_sum(&numbers, 7), 500500);
    }

    #[test]
    fn more_parts_than_numbers() {
        assert_eq!(parallel_sum(&[5, 6, 7], 10), 18);
    }

    #[test]
    fn handles_empty_and_zero() {
        assert_eq!(parallel_sum(&[], 3), 0);
        assert_eq!(parallel_sum(&[1, 2, 3], 0), 6);
    }
}
