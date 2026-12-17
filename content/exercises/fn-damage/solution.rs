/// Damage dealt: attack times multiplier, plus a bonus of 1.
pub fn damage(attack: u32, multiplier: u32) -> u32 {
    attack * multiplier + 1
}
