#[cfg(test)]
mod tests {
    commands! {
        enum Spell {
            Light = "lumen",
            Open = "aperio",
            Shield = "protego"
        }
    }

    commands! {
        enum Move {
            North = "n",
            South = "s",
        }
    }

    #[test]
    fn lists_all_in_order() {
        assert_eq!(Spell::ALL, &[Spell::Light, Spell::Open, Spell::Shield]);
    }

    #[test]
    fn gives_words() {
        assert_eq!(Spell::Open.word(), "aperio");
        assert_eq!(Spell::Light.word(), "lumen");
    }

    #[test]
    fn parses_words() {
        assert_eq!(Spell::parse("protego"), Some(Spell::Shield));
        assert_eq!(Spell::parse("abracadabra"), None);
        assert_eq!(Spell::parse(""), None);
    }

    #[test]
    fn parse_ignores_case_and_spaces() {
        assert_eq!(Spell::parse("  LuMeN "), Some(Spell::Light));
    }

    #[test]
    fn round_trips_every_command() {
        for &spell in Spell::ALL {
            assert_eq!(Spell::parse(spell.word()), Some(spell));
        }
    }

    #[test]
    fn works_for_any_enum() {
        assert_eq!(Move::parse("s"), Some(Move::South));
        assert_eq!(Move::ALL.len(), 2);
        assert_eq!(Move::North.word(), "n");
    }
}
