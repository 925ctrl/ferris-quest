/// "Sir " followed by the name.
pub fn new_title(name: &str) -> &str {
    let titled = format!("Sir {name}");
    &titled
}
