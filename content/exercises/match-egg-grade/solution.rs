/// The size grade of an egg from its weight in grams.
pub fn grade(grams: u32) -> &'static str {
    match grams {
        0..=52 => "S",
        53..=62 => "M",
        63..=72 => "L",
        _ => "XL",
    }
}
