#[cfg(test)]
mod tests {
    use super::*;

    fn order(id: u32, item: &str, quantity: u32) -> Order {
        Order { id, item: item.to_string(), quantity }
    }

    fn stock(items: &[(&str, u32)]) -> HashMap<String, u32> {
        items.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn serves_all() {
        let orders = vec![order(3, "sword", 2), order(1, "bow", 1), order(2, "sword", 1)];
        let (report, left) = process(orders, stock(&[("sword", 5), ("bow", 1)]), 2);
        assert_eq!(report.done, vec![1, 2, 3]);
        assert!(report.failed.is_empty());
        assert_eq!(left, stock(&[("sword", 2), ("bow", 0)]));
    }

    #[test]
    fn reports_shortage() {
        let orders: Vec<Order> = (1..=5).map(|id| order(id, "sword", 1)).collect();
        let (report, left) = process(orders, stock(&[("sword", 3)]), 3);
        assert_eq!(report.done.len(), 3);
        assert_eq!(report.failed.len(), 2);
        assert!(report.failed.iter().all(|(_, why)| why == "out of sword"));
        assert_eq!(left, stock(&[("sword", 0)]));
    }

    #[test]
    fn unknown_items() {
        let (report, _) = process(vec![order(7, "dragon", 1)], stock(&[("sword", 1)]), 1);
        assert_eq!(report.failed, vec![(7, String::from("unknown item: dragon"))]);
        assert!(report.done.is_empty());
    }

    #[test]
    fn never_oversells() {
        let orders: Vec<Order> = (1..=200).map(|id| order(id, "arrow", 1)).collect();
        let (report, left) = process(orders, stock(&[("arrow", 150)]), 8);
        assert_eq!(report.done.len(), 150);
        assert_eq!(report.failed.len(), 50);
        assert_eq!(left.get("arrow"), Some(&0));
        let mut all: Vec<u32> = report.done.clone();
        all.extend(report.failed.iter().map(|(id, _)| *id));
        all.sort();
        assert_eq!(all, (1..=200).collect::<Vec<u32>>());
    }

    #[test]
    fn no_orders() {
        let (report, left) = process(Vec::new(), stock(&[("axe", 2)]), 0);
        assert_eq!(report, Report::default());
        assert_eq!(left, stock(&[("axe", 2)]));
    }
}
