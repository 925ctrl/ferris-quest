/// The name in capitals followed by "!!!", for example "FERRIS!!!".
pub fn battle_cry(name: &str) -> String {
    let mut cry = name.to_uppercase();
    cry.push_str("!!!");
    cry
}
