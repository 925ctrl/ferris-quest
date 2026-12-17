#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Product {
    Wheat,
    Milk,
    Eggs,
}

#[derive(Debug, PartialEq)]
pub enum BarnError {
    NotEnough,
}

pub struct Barn {
    wheat: u32,
    milk: u32,
    eggs: u32,
}

impl Barn {
    /// An empty barn.
    pub fn new() -> Self {
        // Your code here
        todo!("an empty barn")
    }

    /// Adds `amount` of the product.
    pub fn store(&mut self, product: Product, amount: u32) {
        // Your code here
        todo!("store {amount} of {product:?} next to {} wheat", self.wheat)
    }

    /// How much of the product there is.
    pub fn count(&self, product: Product) -> u32 {
        // Your code here
        todo!("count {product:?} among {} milk and {} eggs", self.milk, self.eggs)
    }

    /// Takes `amount` of the product out and returns how much is left.
    pub fn take(&mut self, product: Product, amount: u32) -> Result<u32, BarnError> {
        // Your code here
        todo!("take {amount} of {product:?}")
    }
}
