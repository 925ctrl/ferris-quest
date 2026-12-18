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

    // Your code here: add, total_weight, total_value, most_valuable, find and names
}
