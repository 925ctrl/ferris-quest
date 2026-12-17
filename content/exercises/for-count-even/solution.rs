/// How many even numbers there are from 1 to `limit`, both included.
pub fn count_even(limit: u32) -> u32 {
    let mut count = 0;
    for n in 1..=limit {
        if n % 2 == 0 {
            count += 1;
        }
    }
    count
}
