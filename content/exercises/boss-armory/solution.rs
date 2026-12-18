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

fn serve(order: &Order, stock: &Mutex<HashMap<String, u32>>) -> Result<(), String> {
    let mut stock = stock.lock().unwrap();
    match stock.get_mut(&order.item) {
        None => Err(format!("unknown item: {}", order.item)),
        Some(left) if *left < order.quantity => Err(format!("out of {}", order.item)),
        Some(left) => {
            *left -= order.quantity;
            Ok(())
        }
    }
}

/// Serves the orders with `workers` threads; returns the report and the stock left.
pub fn process(orders: Vec<Order>, stock: HashMap<String, u32>, workers: usize) -> (Report, HashMap<String, u32>) {
    let queue = Arc::new(Mutex::new(VecDeque::from(orders)));
    let stock = Arc::new(Mutex::new(stock));
    let (tx, rx) = mpsc::channel();

    let handles: Vec<_> = (0..workers.max(1))
        .map(|_| {
            let queue = Arc::clone(&queue);
            let stock = Arc::clone(&stock);
            let tx = tx.clone();
            thread::spawn(move || {
                loop {
                    let next = queue.lock().unwrap().pop_front();
                    let Some(order) = next else { break };
                    let result = serve(&order, &stock).map(|_| order.id).map_err(|e| (order.id, e));
                    tx.send(result).unwrap();
                }
            })
        })
        .collect();
    drop(tx);

    let mut report = Report::default();
    for result in rx {
        match result {
            Ok(id) => report.done.push(id),
            Err(failure) => report.failed.push(failure),
        }
    }
    for handle in handles {
        handle.join().unwrap();
    }
    report.done.sort();
    report.failed.sort();
    let left = stock.lock().unwrap().clone();
    (report, left)
}
