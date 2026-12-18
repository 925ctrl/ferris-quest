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

impl Event {
    fn name(&self) -> &'static str {
        match self {
            Event::Add(_) => "add",
            Event::Pay(_) => "pay",
            Event::Ship(_) => "ship",
            Event::Cancel(_) => "cancel",
        }
    }
}

impl Order {
    pub fn new() -> Order {
        Order::Cart { items: Vec::new() }
    }

    pub fn state_name(&self) -> &'static str {
        match self {
            Order::Cart { .. } => "cart",
            Order::Paid { .. } => "paid",
            Order::Shipped { .. } => "shipped",
            Order::Cancelled { .. } => "cancelled",
        }
    }

    pub fn apply(self, event: Event) -> Result<Order, FlowError> {
        match (self, event) {
            (Order::Cart { mut items }, Event::Add(item)) => {
                items.push(item);
                Ok(Order::Cart { items })
            }
            (Order::Cart { items }, Event::Pay(_)) if items.is_empty() => Err(FlowError::EmptyCart),
            (Order::Cart { items }, Event::Pay(amount)) => Ok(Order::Paid { items, amount }),
            (Order::Paid { items, .. }, Event::Ship(tracking)) => Ok(Order::Shipped { items, tracking }),
            (Order::Cart { .. } | Order::Paid { .. }, Event::Cancel(reason)) => Ok(Order::Cancelled { reason }),
            (order, event) => Err(FlowError::NotAllowed { state: order.state_name(), event: event.name() }),
        }
    }
}
