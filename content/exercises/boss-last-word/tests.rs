#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_of_many() {
        assert_eq!(last_word("el bosque encantado"), "encantado");
    }

    #[test]
    fn single_word() {
        assert_eq!(last_word("Ent"), "Ent");
    }

    #[test]
    fn non_ascii() {
        assert_eq!(last_word("feliz año"), "año");
    }

    #[test]
    fn slice_of_string() {
        let phrase = String::from("guardián del camino");
        let word = last_word(&phrase);
        assert_eq!(word, "camino");
    }
}
