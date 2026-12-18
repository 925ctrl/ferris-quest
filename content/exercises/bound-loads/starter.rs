pub trait Weigh {
    fn weight(&self) -> u32;
}

#[derive(Debug, PartialEq)]
pub struct Chest {
    pub kg: u32,
}

#[derive(Debug, PartialEq)]
pub struct Barrel {
    pub liters: u32,
}

impl Weigh for Chest {
    fn weight(&self) -> u32 {
        self.kg
    }
}

impl Weigh for Barrel {
    fn weight(&self) -> u32 {
        self.liters + 5
    }
}

// Your code here: write total_weight, heaviest and heavier.
// For example: pub fn total_weight<T: Weigh>(items: &[T]) -> u32 { ... }
