pub mod bank {
    /// What every transfer costs the sender.
    pub const FEE: u32 = 1;

    pub struct Account {
        pub owner: String,
        balance: u32,
        history: Vec<String>,
    }

    impl Account {
        pub fn open(owner: &str, coins: u32) -> Self {
            // Your code here
            todo!("open an account for {owner} with {coins}")
        }

        pub fn balance(&self) -> u32 {
            // Your code here
            todo!("{}", self.balance)
        }

        pub fn deposit(&mut self, coins: u32) {
            // Your code here
            todo!("deposit {coins} into {:?}", self.history)
        }

        /// Takes `coins` out and returns the new balance.
        pub fn withdraw(&mut self, coins: u32) -> Result<u32, String> {
            // Your code here
            todo!("withdraw {coins}")
        }

        pub fn history(&self) -> &[String] {
            // Your code here
            todo!()
        }
    }

    /// Moves `coins` from `from` to `to`; the sender also pays `FEE`.
    pub fn transfer(from: &mut Account, to: &mut Account, coins: u32) -> Result<(), String> {
        // Your code here
        todo!("move {coins} from {} to {}", from.owner, to.owner)
    }
}
