use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct Chest {
    pub coins: u32,
    pub log: Vec<String>,
}

/// A new shared chest with `coins` and an empty log.
pub fn shared_chest(coins: u32) -> Rc<RefCell<Chest>> {
    Rc::new(RefCell::new(Chest { coins, log: Vec::new() }))
}

pub struct Crew {
    pub name: String,
    chest: Rc<RefCell<Chest>>,
}

impl Crew {
    pub fn new(name: &str, chest: &Rc<RefCell<Chest>>) -> Self {
        Crew { name: name.to_string(), chest: Rc::clone(chest) }
    }

    pub fn deposit(&self, coins: u32) {
        let mut chest = self.chest.borrow_mut();
        chest.coins += coins;
        chest.log.push(format!("{} +{coins}", self.name));
    }

    /// Takes `coins` out and returns what is left.
    pub fn withdraw(&self, coins: u32) -> Result<u32, String> {
        let mut chest = self.chest.borrow_mut();
        if chest.coins < coins {
            return Err(format!("not enough coins: {}", chest.coins));
        }
        chest.coins -= coins;
        chest.log.push(format!("{} -{coins}", self.name));
        Ok(chest.coins)
    }

    pub fn balance(&self) -> u32 {
        self.chest.borrow().coins
    }

    pub fn history(&self) -> Vec<String> {
        self.chest.borrow().log.clone()
    }
}
