#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_longest() {
        assert_eq!(longest("swamp", "pond"), "swamp");
        assert_eq!(longest("ab", "cd"), "ab");
    }

    #[test]
    fn longest_word_outlives_slice() {
        let text = String::from("a swamp of frogs");
        let best;
        {
            let words: Vec<&str> = text.split_whitespace().collect();
            best = longest_word(&words);
        }
        assert_eq!(best, Some("swamp"));
    }

    #[test]
    fn longest_word_empty() {
        assert_eq!(longest_word(&[]), None);
    }

    #[test]
    fn strips_prefix() {
        let text = String::from("rest 4");
        let rest;
        {
            let prefix = String::from("rest ");
            rest = after_prefix(&text, &prefix);
        }
        assert_eq!(rest, "4");
    }

    #[test]
    fn keeps_text_without_prefix() {
        assert_eq!(after_prefix("mud", "rest "), "mud");
    }
}
