use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum PotionError {
    MissingColon,
    NoName,
    BadAmount(ParseIntError),
}

impl From<ParseIntError> for PotionError {
    fn from(e: ParseIntError) -> Self {
        PotionError::BadAmount(e)
    }
}

/// Reads one line such as "toad eye: 3".
pub fn parse_ingredient(line: &str) -> Result<(String, u32), PotionError> {
    let (name, drops) = line.split_once(':').ok_or(PotionError::MissingColon)?;
    let name = name.trim();
    if name.is_empty() {
        return Err(PotionError::NoName);
    }
    let drops: u32 = drops.trim().parse()?;
    Ok((name.to_string(), drops))
}

/// All the drops in the recipe, skipping empty lines.
pub fn total_drops(recipe: &str) -> Result<u32, PotionError> {
    let mut total = 0;
    for line in recipe.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += parse_ingredient(line)?.1;
    }
    Ok(total)
}
