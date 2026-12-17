/// n + (n - 1) + ... + 1, computed with a while loop.
pub fn countdown_sum(n: u32) -> u32 {
    let mut total = 0;
    let mut current = n;
    while current > 0 {
        total += current;
        current -= 1;
    }
    total
}
