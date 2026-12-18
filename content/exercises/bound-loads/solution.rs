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

/// The weight of every item together.
pub fn total_weight<T: Weigh>(items: &[T]) -> u32 {
    items.iter().map(|i| i.weight()).sum()
}

/// The heaviest item (the first one on a tie).
pub fn heaviest<T: Weigh>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in items {
        if item.weight() > best.weight() {
            best = item;
        }
    }
    Some(best)
}

/// Whether `a` weighs more than `b`.
pub fn heavier(a: &impl Weigh, b: &impl Weigh) -> bool {
    a.weight() > b.weight()
}
