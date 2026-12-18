#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> String {
        text.to_string()
    }

    #[test]
    fn happy_path() {
        let order = Order::new()
            .apply(Event::Add(s("sword")))
            .and_then(|o| o.apply(Event::Add(s("shield"))))
            .and_then(|o| o.apply(Event::Pay(30)))
            .and_then(|o| o.apply(Event::Ship(s("FQ-7"))))
            .unwrap();
        assert_eq!(order, Order::Shipped { items: vec![s("sword"), s("shield")], tracking: s("FQ-7") });
    }

    #[test]
    fn cannot_pay_empty_cart() {
        assert_eq!(Order::new().apply(Event::Pay(10)), Err(FlowError::EmptyCart));
    }

    #[test]
    fn cancels_before_shipping() {
        assert_eq!(Order::new().apply(Event::Cancel(s("changed my mind"))), Ok(Order::Cancelled { reason: s("changed my mind") }));
        let paid = Order::Paid { items: vec![s("bow")], amount: 12 };
        assert_eq!(paid.apply(Event::Cancel(s("too slow"))), Ok(Order::Cancelled { reason: s("too slow") }));
    }

    #[test]
    fn rejects_invalid_events() {
        assert_eq!(Order::new().apply(Event::Ship(s("X"))), Err(FlowError::NotAllowed { state: "cart", event: "ship" }));
        let paid = Order::Paid { items: vec![s("bow")], amount: 12 };
        assert_eq!(paid.apply(Event::Add(s("arrow"))), Err(FlowError::NotAllowed { state: "paid", event: "add" }));
        let shipped = Order::Shipped { items: vec![s("bow")], tracking: s("T") };
        assert_eq!(shipped.apply(Event::Cancel(s("late"))), Err(FlowError::NotAllowed { state: "shipped", event: "cancel" }));
        let cancelled = Order::Cancelled { reason: s("r") };
        assert_eq!(cancelled.apply(Event::Pay(1)), Err(FlowError::NotAllowed { state: "cancelled", event: "pay" }));
    }

    #[test]
    fn names_states() {
        assert_eq!(Order::new().state_name(), "cart");
        assert_eq!(Order::Paid { items: vec![], amount: 1 }.state_name(), "paid");
        assert_eq!(Order::Shipped { items: vec![], tracking: s("t") }.state_name(), "shipped");
        assert_eq!(Order::Cancelled { reason: s("r") }.state_name(), "cancelled");
    }
}
