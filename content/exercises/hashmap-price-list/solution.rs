use std::collections::HashMap;

/// Product → lowest price seen for it.
pub fn price_list(items: &[(&str, u32)]) -> HashMap<String, u32> {
    let mut prices = HashMap::new();
    for &(name, price) in items {
        match prices.get(name) {
            Some(&old) if old <= price => {}
            _ => {
                prices.insert(name.to_string(), price);
            }
        }
    }
    prices
}

/// What `amount` units of `product` cost, if it is on the list.
pub fn cost(prices: &HashMap<String, u32>, product: &str, amount: u32) -> Option<u32> {
    prices.get(product).map(|&price| price * amount)
}
