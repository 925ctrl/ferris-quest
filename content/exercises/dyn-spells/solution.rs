pub trait Spell {
    fn name(&self) -> String;
    fn damage(&self) -> u32;
}

pub struct Fireball;

pub struct Frost {
    pub power: u32,
}

impl Spell for Fireball {
    fn name(&self) -> String {
        String::from("fireball")
    }

    fn damage(&self) -> u32 {
        30
    }
}

impl Spell for Frost {
    fn name(&self) -> String {
        String::from("frost")
    }

    fn damage(&self) -> u32 {
        self.power * 2
    }
}

/// The spell taught by a magic word.
pub fn learn(word: &str) -> Option<Box<dyn Spell>> {
    match word {
        "fire" => Some(Box::new(Fireball)),
        "ice" => Some(Box::new(Frost { power: 10 })),
        _ => None,
    }
}

/// The damage of every spell in the book.
pub fn total_damage(book: &[Box<dyn Spell>]) -> u32 {
    book.iter().map(|s| s.damage()).sum()
}

/// The name of the strongest spell (the first one on a tie).
pub fn strongest(book: &[Box<dyn Spell>]) -> Option<String> {
    let mut best = book.first()?;
    for spell in book {
        if spell.damage() > best.damage() {
            best = spell;
        }
    }
    Some(best.name())
}
