/// Adds " +1" to the weapon and gives it back.
pub fn enchant(mut weapon: String) -> String {
    weapon.push_str(" +1");
    weapon
}
