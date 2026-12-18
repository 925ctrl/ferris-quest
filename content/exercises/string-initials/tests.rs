#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_names() {
        assert_eq!(initials(&["Lola", "Paco", "Rita"]), "LPR");
    }

    #[test]
    fn multibyte_letters() {
        assert_eq!(initials(&["Ñoño", "Élia", "🦀 Ferris"]), "ÑÉ🦀");
    }

    #[test]
    fn skips_empty() {
        assert_eq!(initials(&["", "Uva", ""]), "U");
        assert_eq!(initials(&[]), "");
    }
}
