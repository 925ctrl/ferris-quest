#[derive(Debug, PartialEq)]
pub enum Product {
    Wheat,
    Milk,
    Eggs,
}

#[derive(Debug, PartialEq)]
pub struct Order {
    pub product: Product,
    pub amount: u32,
}

/// Reads an order such as "trigo 5". Anything invalid gives None.
pub fn parse_order(text: &str) -> Option<Order> {
    let Some((name, amount)) = text.split_once(' ') else {
        return None;
    };
    let product = match name {
        "trigo" => Product::Wheat,
        "leche" => Product::Milk,
        "huevos" => Product::Eggs,
        _ => return None,
    };
    let Ok(amount) = amount.parse::<u32>() else {
        return None;
    };
    if amount == 0 {
        return None;
    }
    Some(Order { product, amount })
}
