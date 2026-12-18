use std::sync::Mutex;

pub struct Vaults {
    vaults: Vec<Mutex<u32>>,
}

impl Vaults {
    pub fn new(amounts: &[u32]) -> Self {
        Vaults { vaults: amounts.iter().map(|a| Mutex::new(*a)).collect() }
    }

    pub fn balance(&self, i: usize) -> Option<u32> {
        self.vaults.get(i).map(|v| *v.lock().unwrap())
    }

    /// Moves `amount` from `from` to `to`, always locking the lower index first.
    pub fn transfer(&self, from: usize, to: usize, amount: u32) -> Result<(), String> {
        for i in [from, to] {
            if i >= self.vaults.len() {
                return Err(format!("no vault: {i}"));
            }
        }
        if from == to {
            return Err(String::from("same vault"));
        }
        let (low, high) = if from < to { (from, to) } else { (to, from) };
        let mut a = self.vaults[low].lock().unwrap();
        let mut b = self.vaults[high].lock().unwrap();
        let (src, dst) = if from < to { (&mut *a, &mut *b) } else { (&mut *b, &mut *a) };
        if *src < amount {
            return Err(format!("not enough gold in {from}"));
        }
        *src -= amount;
        *dst += amount;
        Ok(())
    }

    pub fn total(&self) -> u32 {
        self.vaults.iter().map(|v| *v.lock().unwrap()).sum()
    }
}
