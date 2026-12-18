/// Reads a depth, ignoring the spaces around it.
pub fn parse_depth(text: &str) -> Result<u32, String> {
    let text = text.trim();
    text.parse::<u32>().map_err(|_| format!("not a depth: {text}"))
}

/// The depth, or 0 if the text is not a number.
pub fn depth_or_zero(text: &str) -> u32 {
    parse_depth(text).unwrap_or(0)
}

/// Where the lantern called `name` is.
pub fn find_lantern(lanterns: &[&str], name: &str) -> Result<usize, String> {
    lanterns
        .iter()
        .position(|&l| l == name)
        .ok_or(format!("no lantern called {name}"))
}
