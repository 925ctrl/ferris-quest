use std::collections::{HashMap, VecDeque};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
pub struct Order {
    pub id: u32,
    pub item: String,
    pub quantity: u32,
}

#[derive(Debug, Default, PartialEq)]
pub struct Report {
    /// Ids of the orders served, sorted.
    pub done: Vec<u32>,
    /// Ids of the orders that failed and why, sorted by id.
    pub failed: Vec<(u32, String)>,
}

/// Serves the orders with `workers` threads; returns the report and the stock left.
pub fn process(orders: Vec<Order>, stock: HashMap<String, u32>, workers: usize) -> (Report, HashMap<String, u32>) {
    // Your code here
    let _shared: Option<Arc<Mutex<VecDeque<Order>>>> = None;
    todo!(
        "serve {orders:?} from {stock:?} with {workers} workers, {:?} {:?}",
        mpsc::channel::<u32>(),
        thread::current().id()
    )
}
