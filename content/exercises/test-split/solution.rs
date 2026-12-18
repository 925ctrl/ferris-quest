/// Each one's share and what is left over. Panics if `crew` is 0.
pub fn split_loot(coins: u32, crew: u32) -> (u32, u32) {
    if crew == 0 {
        panic!("no crew to share with");
    }
    (coins / crew, coins % crew)
}

/// Like `split_loot`, but an empty crew is an error instead of a panic.
pub fn try_split(coins: u32, crew: u32) -> Result<(u32, u32), String> {
    if crew == 0 {
        return Err(String::from("no crew to share with"));
    }
    Ok(split_loot(coins, crew))
}

/// Reads `"<coins>/<crew>"` and splits it.
pub fn parse_loot(text: &str) -> Result<(u32, u32), String> {
    let bad = || format!("bad loot: {text}");
    let (coins, crew) = text.split_once('/').ok_or_else(bad)?;
    let coins: u32 = coins.trim().parse().map_err(|_| bad())?;
    let crew: u32 = crew.trim().parse().map_err(|_| bad())?;
    try_split(coins, crew)
}
