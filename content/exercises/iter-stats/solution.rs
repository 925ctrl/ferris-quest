/// The hour that sold the most (the first one on a tie) and its sales.
pub fn best_hour(sales: &[u32]) -> Option<(usize, u32)> {
    let mut best: Option<(usize, u32)> = None;
    for (hour, &amount) in sales.iter().enumerate() {
        match best {
            Some((_, top)) if top >= amount => {}
            _ => best = Some((hour, amount)),
        }
    }
    best
}

/// All the sales added up.
pub fn total(sales: &[u32]) -> u32 {
    sales.iter().sum()
}
