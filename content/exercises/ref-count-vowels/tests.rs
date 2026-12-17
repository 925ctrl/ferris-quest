#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_ferris() {
        assert_eq!(count_vowels("ferris"), 2);
    }

    #[test]
    fn no_vowels() {
        assert_eq!(count_vowels("rhythm"), 0);
        assert_eq!(count_vowels(""), 0);
    }

    #[test]
    fn string_still_usable() {
        let spell = String::from("bola de fuego");
        assert_eq!(count_vowels(&spell), 6);
        assert_eq!(spell, "bola de fuego");
    }
}
