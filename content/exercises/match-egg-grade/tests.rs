#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(grade(40), "S");
        assert_eq!(grade(52), "S");
    }

    #[test]
    fn medium() {
        assert_eq!(grade(53), "M");
        assert_eq!(grade(62), "M");
    }

    #[test]
    fn large() {
        assert_eq!(grade(63), "L");
        assert_eq!(grade(72), "L");
    }

    #[test]
    fn extra_large() {
        assert_eq!(grade(73), "XL");
        assert_eq!(grade(90), "XL");
    }
}
