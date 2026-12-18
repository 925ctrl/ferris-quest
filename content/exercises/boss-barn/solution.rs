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
        Self { wheat: 0, milk: 0, eggs: 0 }
    }

    /// The field that holds this product.
    fn slot(&mut self, product: Product) -> &mut u32 {
        match product {
            Product::Wheat => &mut self.wheat,
            Product::Milk => &mut self.milk,
            Product::Eggs => &mut self.eggs,
        }
    }

    /// Adds `amount` of the product.
    pub fn store(&mut self, product: Product, amount: u32) {
        *self.slot(product) += amount;
    }

    /// How much of the product there is.
    pub fn count(&self, product: Product) -> u32 {
        match product {
            Product::Wheat => self.wheat,
            Product::Milk => self.milk,
            Product::Eggs => self.eggs,
        }
    }

    /// Takes `amount` of the product out and returns how much is left.
    pub fn take(&mut self, product: Product, amount: u32) -> Result<u32, BarnError> {
        let slot = self.slot(product);
        if *slot < amount {
            return Err(BarnError::NotEnough);
        }
        *slot -= amount;
        Ok(*slot)
    }
}
