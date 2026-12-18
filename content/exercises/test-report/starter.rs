#[derive(Debug, Default, PartialEq)]
pub struct Summary {
    pub passed: u32,
    pub failed: u32,
    pub ignored: u32,
    pub failures: Vec<String>,
}

/// Counts the `test <name> ... <result>` lines of a `cargo test` output.
pub fn summarize(output: &str) -> Summary {
    // Your code here
    todo!("summarize {output}")
}

/// The final line, like `cargo test` writes it.
pub fn verdict(summary: &Summary) -> String {
    // Your code here
    todo!("verdict for {summary:?}")
}
