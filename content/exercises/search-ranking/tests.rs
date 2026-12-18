#[cfg(test)]
mod tests {
    use super::*;

    fn market() -> Vec<Stall> {
        vec![
            Stall { name: String::from("queso"), sales: 8 },
            Stall { name: String::from("pan"), sales: 15 },
            Stall { name: String::from("miel"), sales: 11 },
        ]
    }

    #[test]
    fn ranks_top_two() {
        assert_eq!(top_stalls(&market(), 2), vec!["pan", "miel"]);
    }

    #[test]
    fn fewer_than_n() {
        assert_eq!(top_stalls(&market(), 5), vec!["pan", "miel", "queso"]);
    }

    #[test]
    fn finds_by_name() {
        let stalls = market();
        assert_eq!(sales_of(&stalls, "miel"), Some(11));
        assert_eq!(sales_of(&stalls, "vino"), None);
    }

    #[test]
    fn checks_all_sold() {
        let mut stalls = market();
        assert!(all_sold(&stalls));
        stalls.push(Stall { name: String::from("vino"), sales: 0 });
        assert!(!all_sold(&stalls));
    }
}
