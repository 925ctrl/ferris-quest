#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_hay() {
        assert_eq!(feed(Some(12), 4), "Cada animal come 3 kg");
    }

    #[test]
    fn rounds_down() {
        assert_eq!(feed(Some(10), 3), "Cada animal come 3 kg");
    }

    #[test]
    fn no_hay() {
        assert_eq!(feed(None, 4), "Sin heno");
    }

    #[test]
    fn no_animals() {
        assert_eq!(feed(Some(12), 0), "Sin animales");
    }
}
