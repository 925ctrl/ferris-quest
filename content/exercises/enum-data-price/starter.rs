pub enum Product {
    Egg,
    Milk(u32),
    Wool { kilos: u32, dyed: bool },
}

/// How many coins the product sells for.
pub fn price(product: &Product) -> u32 {
    // Your code here
    let _ = product;
    todo!("put a price on the product")
}
