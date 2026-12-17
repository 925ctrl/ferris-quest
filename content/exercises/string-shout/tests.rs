#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts_ferris() {
        assert_eq!(battle_cry("Ferris"), "FERRIS!!!");
    }

    #[test]
    fn shouts_empty() {
        assert_eq!(battle_cry(""), "!!!");
    }
}
