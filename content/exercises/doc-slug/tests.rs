#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_titles() {
        assert_eq!(slugify("Hello, World!"), "hello-world");
        assert_eq!(slugify("  Rust 2024  "), "rust-2024");
        assert_eq!(slugify("Cargo -- the  Workshop"), "cargo-the-workshop");
    }

    #[test]
    fn slug_without_letters_is_empty() {
        assert_eq!(slugify("!!!"), "");
    }

    #[test]
    fn rounds_minutes_up() {
        let text = "word ".repeat(450);
        assert_eq!(reading_minutes(&text, 200), 3);
        assert_eq!(reading_minutes("one two", 2), 1);
        assert_eq!(reading_minutes("", 200), 0);
    }

    #[test]
    #[should_panic(expected = "words_per_minute must be positive")]
    fn zero_speed_panics() {
        reading_minutes("some words", 0);
    }

    #[test]
    fn cuts_excerpts() {
        assert_eq!(excerpt("the quick brown fox", 2), "the quick...");
        assert_eq!(excerpt("short  text", 5), "short text");
        assert_eq!(excerpt("exactly two", 2), "exactly two");
    }
}
