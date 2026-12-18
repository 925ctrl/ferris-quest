use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct Chest {
    pub coins: u32,
    pub log: Vec<String>,
}

/// A new shared chest with `coins` and an empty log.
pub fn shared_chest(coins: u32) -> Rc<RefCell<Chest>> {
    // Your code here
    todo!("a chest with {coins} coins")
}

pub struct Crew {
    pub name: String,
    chest: Rc<RefCell<Chest>>,
}

impl Crew {
    pub fn new(name: &str, chest: &Rc<RefCell<Chest>>) -> Self {
        // Your code here
        todo!("{name} joins a crew sharing {:?}", chest.borrow())
    }

    pub fn deposit(&self, coins: u32) {
        // Your code here
        todo!("{} puts {coins} in {:?}", self.name, self.chest.borrow())
    }

    /// Takes `coins` out and returns what is left.
    pub fn withdraw(&self, coins: u32) -> Result<u32, String> {
        // Your code here
        todo!("{} takes {coins}", self.name)
    }

    pub fn balance(&self) -> u32 {
        // Your code here
        todo!()
    }

    pub fn history(&self) -> Vec<String> {
        // Your code here
        todo!()
    }
}
