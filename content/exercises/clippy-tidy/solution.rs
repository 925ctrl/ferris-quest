pub fn average(scores: &[u32]) -> Option<f64> {
    if scores.is_empty() {
        return None;
    }
    let total: u32 = scores.iter().sum();
    Some(f64::from(total) / scores.len() as f64)
}

/// How many scores reach at least `min`.
pub fn passed(scores: &[u32], min: u32) -> usize {
    scores.iter().filter(|s| **s >= min).count()
}

pub fn best(scores: &[u32]) -> Option<u32> {
    scores.iter().max().copied()
}

pub fn shout(name: &str) -> String {
    format!("{}!", name.to_uppercase())
}
