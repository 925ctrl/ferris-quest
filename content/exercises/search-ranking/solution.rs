#[derive(Debug, PartialEq)]
pub struct Stall {
    pub name: String,
    pub sales: u32,
}

/// The names of the `n` best-selling stalls, best first.
pub fn top_stalls(stalls: &[Stall], n: usize) -> Vec<String> {
    let mut ranked: Vec<&Stall> = stalls.iter().collect();
    ranked.sort_by_key(|stall| stall.sales);
    ranked.reverse();
    ranked.iter().take(n).map(|stall| stall.name.clone()).collect()
}

/// The sales of the stall with that name, if there is one.
pub fn sales_of(stalls: &[Stall], name: &str) -> Option<u32> {
    stalls.iter().find(|stall| stall.name == name).map(|stall| stall.sales)
}

/// Whether every stall sold something.
pub fn all_sold(stalls: &[Stall]) -> bool {
    stalls.iter().all(|stall| stall.sales > 0)
}
