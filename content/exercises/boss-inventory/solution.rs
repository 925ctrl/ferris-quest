/// Adds `item` to the end of the bag, after ", " unless the bag is empty.
pub fn add_item(bag: &mut String, item: &str) {
    if !bag.is_empty() {
        bag.push_str(", ");
    }
    bag.push_str(item);
}

/// How many items are in the bag. An empty bag has none.
pub fn count_items(bag: &str) -> usize {
    if bag.is_empty() {
        return 0;
    }
    let mut commas = 0;
    for c in bag.chars() {
        if c == ',' {
            commas += 1;
        }
    }
    commas + 1
}
