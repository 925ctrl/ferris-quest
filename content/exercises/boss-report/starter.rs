use std::collections::HashMap;

/// Units sold per product, from lines like "Uva 3", sorted by product.
pub fn daily_report(log: &str) -> Vec<(String, u32)> {
    let totals: HashMap<String, u32> = HashMap::new();
    // Your code here
    todo!("read the log {log:?} into {} totals", totals.len())
}

/// The product with the most units (the first one alphabetically on a tie).
pub fn best_seller(report: &[(String, u32)]) -> Option<String> {
    // Your code here
    todo!("the best of {} products", report.len())
}
