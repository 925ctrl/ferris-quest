#[derive(Debug, PartialEq)]
pub struct Stall {
    pub name: String,
    pub sales: u32,
}

/// The names of the `n` best-selling stalls, best first.
pub fn top_stalls(stalls: &[Stall], n: usize) -> Vec<String> {
    // Your code here
    todo!("the top {n} of {} stalls", stalls.len())
}

/// The sales of the stall with that name, if there is one.
pub fn sales_of(stalls: &[Stall], name: &str) -> Option<u32> {
    // Your code here
    todo!("look for {name} among {} stalls", stalls.len())
}

/// Whether every stall sold something.
pub fn all_sold(stalls: &[Stall]) -> bool {
    // Your code here
    todo!("check {} stalls", stalls.len())
}
