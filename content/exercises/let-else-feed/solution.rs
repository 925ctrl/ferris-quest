/// How much hay each animal gets.
pub fn feed(hay: Option<u32>, animals: u32) -> String {
    let Some(kilos) = hay else {
        return String::from("Sin heno");
    };
    if animals == 0 {
        return String::from("Sin animales");
    }
    format!("Cada animal come {} kg", kilos / animals)
}
