/// Takes `off` from every price (never below 1), then sorts them.
pub fn discount(prices: &mut Vec<u32>, off: u32) {
    for price in prices.iter_mut() {
        if *price > off {
            *price -= off;
        } else {
            *price = 1;
        }
    }
    prices.sort();
}
