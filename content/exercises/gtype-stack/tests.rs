#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_empty() {
        let s = Stack::<u32>::new();
        assert_eq!(s.len(), 0);
        assert!(s.is_empty());
    }

    #[test]
    fn last_in_first_out() {
        let mut s = Stack::new();
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn peeks_without_removing() {
        let mut s = Stack::new();
        s.push("bottom");
        s.push("top");
        assert_eq!(s.peek(), Some(&"top"));
        assert_eq!(s.len(), 2);
        assert!(!s.is_empty());
    }

    #[test]
    fn works_with_strings() {
        let mut s = Stack::new();
        s.push(String::from("scroll"));
        assert_eq!(s.pop(), Some(String::from("scroll")));
    }
}
