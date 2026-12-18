#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two() {
        assert_eq!(total(" 2", "3 "), Ok(5));
    }

    #[test]
    fn rejects_bad_pair() {
        assert!(total("2", "three").is_err());
        assert!(total("x", "3").is_err());
    }

    #[test]
    fn adds_list() {
        assert_eq!(total_all(&["1", " 2", "3"]), Ok(6));
    }

    #[test]
    fn empty_list_is_zero() {
        assert_eq!(total_all(&[]), Ok(0));
    }

    #[test]
    fn stops_at_bad_item() {
        assert!(total_all(&["1", "mud", "3"]).is_err());
    }
}
