#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    Cart { items: Vec<String> },
    Paid { items: Vec<String>, amount: u32 },
    Shipped { items: Vec<String>, tracking: String },
    Cancelled { reason: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Add(String),
    Pay(u32),
    Ship(String),
    Cancel(String),
}

#[derive(Debug, PartialEq)]
pub enum FlowError {
    EmptyCart,
    NotAllowed { state: &'static str, event: &'static str },
}

impl Order {
    pub fn new() -> Order {
        Order::Cart { items: Vec::new() }
    }

    pub fn state_name(&self) -> &'static str {
        // Your code here
        todo!("the name of {self:?}")
    }

    pub fn apply(self, event: Event) -> Result<Order, FlowError> {
        // Your code here
        todo!("apply {event:?} to {self:?}")
    }
}
