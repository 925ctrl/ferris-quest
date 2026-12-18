/// Each one's share and what is left over. Panics if `crew` is 0.
pub fn split_loot(coins: u32, crew: u32) -> (u32, u32) {
    // Your code here
    todo!("split {coins} among {crew}")
}

/// Like `split_loot`, but an empty crew is an error instead of a panic.
pub fn try_split(coins: u32, crew: u32) -> Result<(u32, u32), String> {
    // Your code here
    todo!("try to split {coins} among {crew}")
}

/// Reads `"<coins>/<crew>"` and splits it.
pub fn parse_loot(text: &str) -> Result<(u32, u32), String> {
    // Your code here
    todo!("parse {text}")
}
