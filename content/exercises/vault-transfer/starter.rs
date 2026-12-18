use std::sync::Mutex;

pub struct Vaults {
    vaults: Vec<Mutex<u32>>,
}

impl Vaults {
    pub fn new(amounts: &[u32]) -> Self {
        // Your code here
        todo!("vaults with {amounts:?}")
    }

    pub fn balance(&self, i: usize) -> Option<u32> {
        // Your code here
        todo!("balance of vault {i} of {}", self.vaults.len())
    }

    /// Moves `amount` from `from` to `to`, always locking the lower index first.
    pub fn transfer(&self, from: usize, to: usize, amount: u32) -> Result<(), String> {
        // Your code here
        todo!("move {amount} from {from} to {to}")
    }

    pub fn total(&self) -> u32 {
        // Your code here
        todo!()
    }
}
