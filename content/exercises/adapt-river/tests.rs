#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_up() {
        assert_eq!(pair_up(&["Ana", "Eva", "Leo"], &[3, 5]), vec!["Ana: 3", "Eva: 5"]);
    }

    #[test]
    fn counts_rises() {
        assert_eq!(rises(&[3, 5, 4, 8, 9]), 3);
        assert_eq!(rises(&[7]), 0);
    }

    #[test]
    fn stops_when_deep() {
        assert_eq!(until_deep(&[1, 2, 5, 3], 4), vec![1, 2]);
    }

    #[test]
    fn joins_letters() {
        assert_eq!(letters(&["big fish!", "eel"]), "bigfisheel");
    }

    #[test]
    fn batches() {
        assert_eq!(batch_totals(&[1, 2, 3, 4, 5], 2), vec![3, 7, 5]);
    }
}
