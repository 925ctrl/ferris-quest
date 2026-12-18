#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_items() {
        assert_eq!(shopping_list("  Pan\nMIEL \nhigos"), vec!["pan", "miel", "higos"]);
    }

    #[test]
    fn skips_blank_and_comments() {
        assert_eq!(shopping_list("# fruta\npera\n\n   \n# fin"), vec!["pera"]);
    }

    #[test]
    fn counts_long_items() {
        let items = vec![String::from("pan"), String::from("piña"), String::from("sandía")];
        assert_eq!(count_long(&items, 4), 2);
    }
}
