pub enum Product {
    Egg,
    Milk(u32),
    Wool { kilos: u32, dyed: bool },
}

/// How many coins the product sells for.
pub fn price(product: &Product) -> u32 {
    match product {
        Product::Egg => 2,
        Product::Milk(liters) => liters * 3,
        Product::Wool { kilos, dyed } => {
            let base = kilos * 10;
            if *dyed { base + 5 } else { base }
        }
    }
}
