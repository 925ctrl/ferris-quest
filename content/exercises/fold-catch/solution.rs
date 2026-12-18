#[derive(Debug, Clone, PartialEq)]
pub struct Fish {
    pub kind: String,
    pub weight: f64,
}

/// The weight of the whole catch.
pub fn total_weight(catch: &[Fish]) -> f64 {
    catch.iter().map(|f| f.weight).sum()
}

/// The heaviest fish.
pub fn heaviest(catch: &[Fish]) -> Option<&Fish> {
    catch.iter().max_by(|a, b| a.weight.total_cmp(&b.weight))
}

/// (fish weighing `min` or more, the rest), in order.
pub fn split_keepers(catch: &[Fish], min: f64) -> (Vec<Fish>, Vec<Fish>) {
    catch.iter().cloned().partition(|f| f.weight >= min)
}

/// The kinds, separated by ", ".
pub fn summary(catch: &[Fish]) -> String {
    catch.iter().fold(String::new(), |mut acc, f| {
        if !acc.is_empty() {
            acc.push_str(", ");
        }
        acc.push_str(&f.kind);
        acc
    })
}
