#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_ferris() {
        assert_eq!(greet("Ferris"), "Hello, Ferris!");
    }

    #[test]
    fn greets_anyone() {
        assert_eq!(greet("Ana"), "Hello, Ana!");
    }
}
