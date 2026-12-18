pub trait Item {
    fn name(&self) -> &str;
    fn weight(&self) -> u32;
    fn value(&self) -> u32;
}

#[derive(Debug, PartialEq)]
pub struct Sword {
    pub name: String,
    pub damage: u32,
}

#[derive(Debug, PartialEq)]
pub struct Gem {
    pub name: String,
    pub carats: u32,
}

impl Item for Sword {
    fn name(&self) -> &str {
        &self.name
    }

    fn weight(&self) -> u32 {
        5
    }

    fn value(&self) -> u32 {
        self.damage * 10
    }
}

impl Item for Gem {
    fn name(&self) -> &str {
        &self.name
    }

    fn weight(&self) -> u32 {
        1
    }

    fn value(&self) -> u32 {
        self.carats * 50
    }
}

pub struct Bag<T> {
    items: Vec<T>,
    max_weight: u32,
}

impl<T: Item> Bag<T> {
    pub fn new(max_weight: u32) -> Self {
        Bag { items: Vec::new(), max_weight }
    }

    /// Puts `item` in, or gives it back if it is too heavy.
    pub fn add(&mut self, item: T) -> Result<(), T> {
        if self.total_weight() + item.weight() > self.max_weight {
            return Err(item);
        }
        self.items.push(item);
        Ok(())
    }

    pub fn total_weight(&self) -> u32 {
        self.items.iter().map(|i| i.weight()).sum()
    }

    pub fn total_value(&self) -> u32 {
        self.items.iter().map(|i| i.value()).sum()
    }

    /// The most valuable item (the first one on a tie).
    pub fn most_valuable(&self) -> Option<&T> {
        let mut best = self.items.first()?;
        for item in &self.items {
            if item.value() > best.value() {
                best = item;
            }
        }
        Some(best)
    }

    pub fn find(&self, name: &str) -> Option<&T> {
        self.items.iter().find(|i| i.name() == name)
    }

    /// The names of the items, in alphabetical order.
    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.items.iter().map(|i| i.name()).collect();
        names.sort();
        names
    }
}
