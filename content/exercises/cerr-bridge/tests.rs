#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_load() {
        assert_eq!(check_load(" 80 ", 100), Ok(80));
        assert_eq!(check_load("100", 100), Ok(100));
    }

    #[test]
    fn empty_load() {
        assert_eq!(check_load("  ", 100), Err(BridgeError::NoLoad));
    }

    #[test]
    fn bad_weight() {
        assert_eq!(check_load(" heavy ", 100), Err(BridgeError::BadWeight("heavy".to_string())));
    }

    #[test]
    fn too_heavy() {
        assert_eq!(check_load("150", 100), Err(BridgeError::TooHeavy { weight: 150, max: 100 }));
    }

    #[test]
    fn readable_messages() {
        assert_eq!(BridgeError::NoLoad.to_string(), "nothing to carry");
        assert_eq!(BridgeError::BadWeight("heavy".to_string()).to_string(), "'heavy' is not a weight");
        assert_eq!(
            BridgeError::TooHeavy { weight: 150, max: 100 }.to_string(),
            "150 kg is over the limit of 100 kg"
        );
    }
}
