#[derive(Debug, Clone, PartialEq)]
pub struct Fish {
    pub kind: String,
    pub weight: f64,
}

/// The weight of the whole catch.
pub fn total_weight(catch: &[Fish]) -> f64 {
    // Your code here
    todo!("weigh {} fish", catch.len())
}

/// The heaviest fish.
pub fn heaviest(catch: &[Fish]) -> Option<&Fish> {
    // Your code here
    todo!("compare {} fish", catch.len())
}

/// (fish weighing `min` or more, the rest), in order.
pub fn split_keepers(catch: &[Fish], min: f64) -> (Vec<Fish>, Vec<Fish>) {
    // Your code here
    todo!("split {} fish at {min}", catch.len())
}

/// The kinds, separated by ", ".
pub fn summary(catch: &[Fish]) -> String {
    // Your code here
    todo!("list {} fish", catch.len())
}
