#[cfg(test)]
mod tests {
    use super::*;

    const TALE: &str = "The Frog King\na frog in a well\nthe princess\na golden ball and a frog";

    #[test]
    fn reads_title() {
        assert_eq!(Scroll::new("  The Frog King \nonce\n").title(), "The Frog King");
    }

    #[test]
    fn empty_title() {
        assert_eq!(Scroll::new("").title(), "");
    }

    #[test]
    fn title_outlives_scroll() {
        let text = String::from(TALE);
        let title;
        {
            let scroll = Scroll::new(&text);
            title = scroll.title();
        }
        assert_eq!(title, "The Frog King");
    }

    #[test]
    fn finds_lines() {
        let text = String::from(TALE);
        let found;
        {
            let scroll = Scroll::new(&text);
            found = scroll.lines_with("frog");
        }
        assert_eq!(found, vec!["a frog in a well", "a golden ball and a frog"]);
    }

    #[test]
    fn finds_longest_line() {
        assert_eq!(Scroll::new(TALE).longest_line(), Some("a golden ball and a frog"));
        assert_eq!(Scroll::new("ab\ncd").longest_line(), Some("ab"));
        assert_eq!(Scroll::new("").longest_line(), None);
    }
}
