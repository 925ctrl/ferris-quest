pub struct Silo {
    pub capacity: u32,
    pub grain: u32,
}

impl Silo {
    /// An empty silo that holds up to `capacity`.
    pub fn new(capacity: u32) -> Self {
        Self { capacity, grain: 0 }
    }

    /// Adds grain; anything over the capacity is lost.
    pub fn fill(&mut self, amount: u32) {
        self.grain += amount;
        if self.grain > self.capacity {
            self.grain = self.capacity;
        }
    }

    /// Whether the silo cannot take any more grain.
    pub fn is_full(&self) -> bool {
        self.grain == self.capacity
    }
}
