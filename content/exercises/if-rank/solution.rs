/// "gold" from 90 up, "silver" from 50 up, otherwise "bronze".
pub fn rank(score: u32) -> &'static str {
    if score >= 90 {
        "gold"
    } else if score >= 50 {
        "silver"
    } else {
        "bronze"
    }
}
