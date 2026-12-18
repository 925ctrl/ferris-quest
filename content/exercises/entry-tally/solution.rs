use std::collections::HashMap;

/// How many times each product was sold, ignoring case and spaces.
pub fn tally(sales: &[&str]) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for sale in sales {
        let name = sale.trim().to_lowercase();
        if name.is_empty() {
            continue;
        }
        *counts.entry(name).or_insert(0) += 1;
    }
    counts
}
