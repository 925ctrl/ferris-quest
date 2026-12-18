#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crosses_route() {
        assert_eq!(cross("mud, rock, rest 4, water", 10).unwrap(), 5);
    }

    #[test]
    fn empty_steps_are_free() {
        assert_eq!(cross("", 7).unwrap(), 7);
        assert_eq!(cross("rock,, rock ,", 7).unwrap(), 5);
    }

    #[test]
    fn unknown_terrain() {
        assert_eq!(cross("rock, lava", 10).unwrap_err().to_string(), "unknown terrain: lava");
    }

    #[test]
    fn bad_rest() {
        assert_eq!(cross("rest lots", 10).unwrap_err().to_string(), "invalid digit found in string");
    }

    #[test]
    fn exhausted_message() {
        let e = Exhausted { step: 3, needed: 5, left: 2 };
        assert_eq!(e.to_string(), "exhausted at step 3: needed 5, had 2");
    }

    #[test]
    fn runs_out() {
        assert_eq!(
            cross("mud, rock, water", 6).unwrap_err().to_string(),
            "exhausted at step 3: needed 5, had 2"
        );
    }

    #[test]
    fn picks_best_route() {
        assert_eq!(best_route(&["water", "lava", "rock", "mud, rest 2"], 6), Some((2, 5)));
    }

    #[test]
    fn best_route_tie_and_none() {
        assert_eq!(best_route(&["rock, rock, rock", "mud", "water"], 5), Some((0, 2)));
        assert_eq!(best_route(&["lava", "water, water"], 5), None);
    }
}
