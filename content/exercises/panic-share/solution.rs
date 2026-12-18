/// Each person's share, or None if there is nobody to share with.
pub fn share(coins: u32, people: u32) -> Option<u32> {
    if people == 0 {
        return None;
    }
    Some(coins / people)
}

/// What is inside the bottle. Panics if it is empty.
pub fn open(bottle: Option<&str>) -> &str {
    bottle.expect("the bottle is empty")
}
