#[cfg(test)]
mod tests {
    use super::*;

    fn farm() -> [Animal; 2] {
        [
            Animal { name: String::from("Lola"), age: 4 },
            Animal { name: String::from("Dolly"), age: 2 },
        ]
    }

    #[test]
    fn finds_age() {
        let animals = farm();
        assert_eq!(age_of(&animals, "Lola"), Some(4));
        assert_eq!(age_of(&animals, "Dolly"), Some(2));
    }

    #[test]
    fn missing_animal() {
        assert_eq!(age_of(&farm(), "Pepa"), None);
    }

    #[test]
    fn describes_found() {
        assert_eq!(describe(&farm(), "Lola"), "Lola tiene 4 años");
    }

    #[test]
    fn describes_missing() {
        assert_eq!(describe(&farm(), "Pepa"), "Pepa no está en la granja");
    }
}
