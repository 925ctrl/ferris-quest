/// The prices you can pay with `budget` coins, in order.
pub fn affordable(prices: &[u32], budget: u32) -> Vec<u32> {
    let mut result = Vec::new();
    for &price in prices {
        if price <= budget {
            result.push(price);
        }
    }
    result
}
