#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words() {
        let f = word_frequencies(&["Long live the King! long"], 2);
        assert_eq!(f.get("long"), Some(&2));
        assert_eq!(f.get("live"), Some(&1));
        assert_eq!(f.get("the"), Some(&1));
        assert_eq!(f.get("king"), Some(&1));
        assert_eq!(f.len(), 4);
    }

    #[test]
    fn splits_on_non_letters() {
        let f = word_frequencies(&["sword,shield--sword 3 times"], 1);
        assert_eq!(f.get("sword"), Some(&2));
        assert_eq!(f.get("shield"), Some(&1));
        assert_eq!(f.get("times"), Some(&1));
        assert_eq!(f.len(), 3);
    }

    #[test]
    fn workers_agree() {
        let villages = ["the mill and the river", "The King rides", "river, mill, KING"];
        let texts: Vec<&str> = (0..300).map(|i| villages[i % 3]).collect();
        let one = word_frequencies(&texts, 1);
        assert_eq!(word_frequencies(&texts, 4), one);
        assert_eq!(word_frequencies(&texts, 0), one);
        assert_eq!(one.get("the"), Some(&300));
    }

    #[test]
    fn ranks_top_words() {
        let f = word_frequencies(&["Long live the King! long"], 1);
        assert_eq!(top_words(&f, 2), vec![(String::from("long"), 2), (String::from("king"), 1)]);
    }

    #[test]
    fn handles_empty() {
        assert!(word_frequencies(&[], 3).is_empty());
        let f = word_frequencies(&["b a b"], 2);
        assert_eq!(top_words(&f, 10), vec![(String::from("b"), 2), (String::from("a"), 1)]);
    }
}
