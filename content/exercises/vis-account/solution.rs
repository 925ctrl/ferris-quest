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
            Account { owner: owner.to_string(), balance: coins, history: Vec::new() }
        }

        pub fn balance(&self) -> u32 {
            self.balance
        }

        pub fn deposit(&mut self, coins: u32) {
            self.balance += coins;
            self.history.push(format!("+{coins}"));
        }

        /// Takes `coins` out and returns the new balance.
        pub fn withdraw(&mut self, coins: u32) -> Result<u32, String> {
            if coins > self.balance {
                return Err(format!("insufficient funds: {}", self.balance));
            }
            self.balance -= coins;
            self.history.push(format!("-{coins}"));
            Ok(self.balance)
        }

        pub fn history(&self) -> &[String] {
            &self.history
        }
    }

    /// Moves `coins` from `from` to `to`; the sender also pays `FEE`.
    pub fn transfer(from: &mut Account, to: &mut Account, coins: u32) -> Result<(), String> {
        from.withdraw(coins + FEE)?;
        to.deposit(coins);
        Ok(())
    }
}
