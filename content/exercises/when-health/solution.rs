#[derive(Debug, PartialEq)]
pub struct Health {
    points: u32,
    max: u32,
}

impl Health {
    /// A health bar, only if `points` fits in `max` and `max` is positive.
    pub fn new(points: u32, max: u32) -> Result<Health, String> {
        if max == 0 {
            return Err("max must be positive".to_string());
        }
        if points > max {
            return Err(format!("{points} is over the max of {max}"));
        }
        Ok(Health { points, max })
    }

    pub fn points(&self) -> u32 {
        self.points
    }

    /// Loses `amount` points, never going below 0.
    pub fn damage(&mut self, amount: u32) {
        self.points = self.points.saturating_sub(amount);
    }

    /// Gains `amount` points, never going over the max.
    pub fn heal(&mut self, amount: u32) {
        self.points = (self.points + amount).min(self.max);
    }

    pub fn is_dead(&self) -> bool {
        self.points == 0
    }
}
