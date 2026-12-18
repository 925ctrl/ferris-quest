/// How many elements are equal to `target`.
pub fn count_equal<T: PartialEq>(items: &[T], target: &T) -> usize {
    items.iter().filter(|&item| item == target).count()
}

/// The largest element (the first one on a tie), or None if empty.
pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// The same pair, the other way round.
pub fn swap<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}
