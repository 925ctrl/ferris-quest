use std::collections::HashMap;

/// Product → lowest price seen for it.
pub fn price_list(items: &[(&str, u32)]) -> HashMap<String, u32> {
    // Your code here
    todo!("a price list from {} items", items.len())
}

/// What `amount` units of `product` cost, if it is on the list.
pub fn cost(prices: &HashMap<String, u32>, product: &str, amount: u32) -> Option<u32> {
    // Your code here
    todo!("{amount} of {product} among {} prices", prices.len())
}
