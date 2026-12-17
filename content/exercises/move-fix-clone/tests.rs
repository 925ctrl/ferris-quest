#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_potions() {
        let (a, b) = twin_potions();
        assert_eq!(a, "Poción");
        assert_eq!(b, "Poción");
    }
}
