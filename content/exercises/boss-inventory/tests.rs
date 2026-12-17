#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_item_alone() {
        let mut bag = String::new();
        add_item(&mut bag, "espada");
        assert_eq!(bag, "espada");
    }

    #[test]
    fn items_separated() {
        let mut bag = String::new();
        add_item(&mut bag, "espada");
        add_item(&mut bag, "escudo");
        add_item(&mut bag, "poción");
        assert_eq!(bag, "espada, escudo, poción");
    }

    #[test]
    fn counts_empty() {
        assert_eq!(count_items(""), 0);
    }

    #[test]
    fn counts_items() {
        assert_eq!(count_items("espada"), 1);
        assert_eq!(count_items("espada, escudo, poción"), 3);
    }

    #[test]
    fn bag_still_owned() {
        let mut bag = String::from("arco");
        assert_eq!(count_items(&bag), 1);
        add_item(&mut bag, "flechas");
        assert_eq!(count_items(&bag), 2);
        assert_eq!(bag, "arco, flechas");
    }
}
