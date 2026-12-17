#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enchants_sword() {
        assert_eq!(enchant(String::from("Espada")), "Espada +1");
    }

    #[test]
    fn enchants_twice() {
        let bow = enchant(String::from("Arco"));
        let bow = enchant(bow);
        assert_eq!(bow, "Arco +1 +1");
    }
}
