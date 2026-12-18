#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_first_repeat() {
        assert_eq!(first_repeat(&[3, 1, 4, 1, 5, 3]), Some(1));
        assert_eq!(first_repeat(&[1, 2, 3]), None);
        assert_eq!(first_repeat(&[]), None);
    }

    #[test]
    fn counts_distinct() {
        assert_eq!(count_distinct(&[5, 5, 1, 2, 2, 2]), 3);
        assert_eq!(count_distinct(&[]), 0);
    }

    #[test]
    fn finds_common() {
        assert_eq!(common(&[4, 1, 3, 1], &[3, 1, 9, 1]), vec![1, 3]);
        assert_eq!(common(&[1, 2], &[3, 4]), Vec::<u32>::new());
    }

    #[test]
    fn handles_big_inputs() {
        let n = 200_000u32;
        let mut values: Vec<u32> = (0..n).collect();
        values.push(n - 1);
        assert_eq!(first_repeat(&values), Some(n - 1));
        assert_eq!(count_distinct(&values), n as usize);
        let evens: Vec<u32> = (0..n).map(|x| x * 2).collect();
        assert_eq!(common(&values, &evens).len(), (n / 2) as usize);
    }
}
