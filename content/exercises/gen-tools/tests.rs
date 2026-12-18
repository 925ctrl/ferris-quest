#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_numbers() {
        assert_eq!(count_equal(&[1, 2, 1, 1], &1), 3);
    }

    #[test]
    fn counts_words() {
        assert_eq!(count_equal(&["frog", "toad"], &"newt"), 0);
    }

    #[test]
    fn finds_largest() {
        assert_eq!(largest(&[3, 9, 2]), Some(&9));
        assert_eq!(largest(&['a', 'z']), Some(&'z'));
    }

    #[test]
    fn largest_of_empty() {
        let empty: [u32; 0] = [];
        assert_eq!(largest(&empty), None);
    }

    #[test]
    fn swaps_pair() {
        assert_eq!(swap((1, "one")), ("one", 1));
    }
}
