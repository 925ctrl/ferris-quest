use std::collections::HashMap;

/// Units sold per product, from lines like "Uva 3", sorted by product.
pub fn daily_report(log: &str) -> Vec<(String, u32)> {
    let mut totals: HashMap<String, u32> = HashMap::new();
    for line in log.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() != 2 {
            continue;
        }
        let Ok(amount) = words[1].parse::<u32>() else {
            continue;
        };
        *totals.entry(words[0].to_lowercase()).or_insert(0) += amount;
    }
    let mut report: Vec<(String, u32)> = totals.into_iter().collect();
    report.sort();
    report
}

/// The product with the most units (the first one alphabetically on a tie).
pub fn best_seller(report: &[(String, u32)]) -> Option<String> {
    let mut best: Option<&(String, u32)> = None;
    for entry in report {
        match best {
            Some(&(_, top)) if top >= entry.1 => {}
            _ => best = Some(entry),
        }
    }
    best.map(|(name, _)| name.clone())
}
