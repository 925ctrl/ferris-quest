pub trait Spell {
    fn name(&self) -> String;
    fn damage(&self) -> u32;
}

pub struct Fireball;

pub struct Frost {
    pub power: u32,
}

// Your code here: impl Spell for Fireball and for Frost

/// The spell taught by a magic word.
pub fn learn(word: &str) -> Option<Box<dyn Spell>> {
    // Your code here
    todo!("learn {word}")
}

/// The damage of every spell in the book.
pub fn total_damage(book: &[Box<dyn Spell>]) -> u32 {
    // Your code here
    todo!("add up {} spells", book.len())
}

/// The name of the strongest spell (the first one on a tie).
pub fn strongest(book: &[Box<dyn Spell>]) -> Option<String> {
    // Your code here
    todo!("pick among {} spells", book.len())
}
