#[derive(Debug, Default, PartialEq)]
pub struct Summary {
    pub passed: u32,
    pub failed: u32,
    pub ignored: u32,
    pub failures: Vec<String>,
}

/// Counts the `test <name> ... <result>` lines of a `cargo test` output.
pub fn summarize(output: &str) -> Summary {
    let mut summary = Summary::default();
    for line in output.lines() {
        let Some(rest) = line.trim().strip_prefix("test ") else { continue };
        let Some((name, result)) = rest.split_once(" ... ") else { continue };
        match result {
            "ok" => summary.passed += 1,
            "FAILED" => {
                summary.failed += 1;
                summary.failures.push(name.to_string());
            }
            "ignored" => summary.ignored += 1,
            _ => {}
        }
    }
    summary
}

/// The final line, like `cargo test` writes it.
pub fn verdict(summary: &Summary) -> String {
    let status = if summary.failed > 0 { "FAILED" } else { "ok" };
    format!(
        "test result: {status}. {} passed; {} failed; {} ignored",
        summary.passed, summary.failed, summary.ignored
    )
}
