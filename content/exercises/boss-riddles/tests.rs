#[cfg(test)]
mod tests {
    use super::*;

    const COMB: Riddle<'static> = Riddle { question: "What has teeth but cannot bite", answer: "A comb" };

    #[test]
    fn parses_riddle() {
        assert_eq!(parse_riddle("What has teeth but cannot bite? A comb"), Some(COMB));
    }

    #[test]
    fn borrows_from_line() {
        let line = String::from("  Where do frogs sit?   on lily pads ");
        let riddle = parse_riddle(&line).unwrap();
        assert_eq!(riddle.question, "Where do frogs sit");
        assert_eq!(riddle.answer, "on lily pads");
    }

    #[test]
    fn rejects_bad_riddles() {
        assert_eq!(parse_riddle("no question here"), None);
        assert_eq!(parse_riddle("? comb"), None);
        assert_eq!(parse_riddle("Teeth?  "), None);
    }

    #[test]
    fn sphinx_default() {
        assert!(Sphinx.accepts(&COMB, "  a COMB "));
        assert!(!Sphinx.accepts(&COMB, "a brush"));
    }

    #[test]
    fn owl_strict() {
        assert!(Owl.accepts(&COMB, "A comb"));
        assert!(!Owl.accepts(&COMB, "a comb"));
        assert!(!Owl.accepts(&COMB, " A comb"));
    }

    #[test]
    fn troll_generous() {
        assert!(Troll.accepts(&COMB, "I think it is a Comb!"));
        assert!(!Troll.accepts(&COMB, "a brush"));
    }

    #[test]
    fn council_votes() {
        let council: Vec<Box<dyn Guardian>> = vec![Box::new(Owl), Box::new(Sphinx), Box::new(Troll)];
        assert_eq!(convinced(&council, &COMB, "a comb"), vec!["Sphinx", "Troll"]);
        assert_eq!(convinced(&council, &COMB, "A comb"), vec!["Owl", "Sphinx", "Troll"]);
    }
}
