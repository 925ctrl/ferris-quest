#[derive(Debug, PartialEq)]
pub struct Health {
    points: u32,
    max: u32,
}

impl Health {
    /// A health bar, only if `points` fits in `max` and `max` is positive.
    pub fn new(points: u32, max: u32) -> Result<Health, String> {
        // Your code here
        todo!("check {points} and {max}")
    }

    pub fn points(&self) -> u32 {
        self.points
    }

    /// Loses `amount` points, never going below 0.
    pub fn damage(&mut self, amount: u32) {
        // Your code here
        todo!("lose {amount} from {}", self.points)
    }

    /// Gains `amount` points, never going over the max.
    pub fn heal(&mut self, amount: u32) {
        // Your code here
        todo!("gain {amount} up to {}", self.max)
    }

    pub fn is_dead(&self) -> bool {
        // Your code here
        todo!()
    }
}
