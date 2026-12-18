#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_slices() {
        assert_eq!(average(&[10, 20]), Some(15.0));
        assert_eq!(average(&[]), None);
    }

    #[test]
    fn counts_passed() {
        assert_eq!(passed(&[4, 5, 6], 5), 2);
        assert_eq!(passed(&[], 5), 0);
    }

    #[test]
    fn best_score() {
        assert_eq!(best(&[7, 9, 8]), Some(9));
        assert_eq!(best(&[]), None);
    }

    #[test]
    fn shouts_str() {
        assert_eq!(shout("ana"), "ANA!");
        let name = String::from("leo");
        assert_eq!(shout(&name), "LEO!");
    }
}
