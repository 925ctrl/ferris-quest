pub struct Silo {
    pub capacity: u32,
    pub grain: u32,
}

impl Silo {
    /// An empty silo that holds up to `capacity`.
    pub fn new(capacity: u32) -> Self {
        // Your code here
        todo!("a silo for {capacity}")
    }

    /// Adds grain; anything over the capacity is lost.
    pub fn fill(&mut self, amount: u32) {
        // Your code here
        todo!("add {amount} to {}", self.grain)
    }

    /// Whether the silo cannot take any more grain.
    pub fn is_full(&self) -> bool {
        // Your code here
        todo!("is {} of {} full?", self.grain, self.capacity)
    }
}
