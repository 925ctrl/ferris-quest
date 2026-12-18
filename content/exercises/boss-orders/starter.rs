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
    // Your code here
    todo!("read the order {text:?}")
}
