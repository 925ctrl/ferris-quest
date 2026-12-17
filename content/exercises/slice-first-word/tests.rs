#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_of_many() {
        assert_eq!(first_word("hola mundo cruel"), "hola");
    }

    #[test]
    fn single_word() {
        assert_eq!(first_word("Ferris"), "Ferris");
    }

    #[test]
    fn non_ascii() {
        assert_eq!(first_word("año nuevo"), "año");
    }
}
