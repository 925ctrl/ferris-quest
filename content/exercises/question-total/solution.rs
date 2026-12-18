use std::num::ParseIntError;

/// The sum of two numbers written as text.
pub fn total(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x: u32 = a.trim().parse()?;
    let y: u32 = b.trim().parse()?;
    Ok(x + y)
}

/// The sum of every number in the list.
pub fn total_all(items: &[&str]) -> Result<u32, ParseIntError> {
    let mut sum = 0;
    for item in items {
        sum += item.trim().parse::<u32>()?;
    }
    Ok(sum)
}
