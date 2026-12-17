#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_ferris() {
        assert_eq!(new_title("Ferris"), "Sir Ferris");
    }

    #[test]
    fn titles_ana() {
        assert_eq!(new_title("Ana"), "Sir Ana");
    }
}
