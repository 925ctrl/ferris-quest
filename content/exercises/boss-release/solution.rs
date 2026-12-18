use std::fmt;

/// Kinds of change, from smallest to biggest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    Fix,
    Feature,
    Breaking,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Reads `"fix: ..."`, `"feat: ..."` or `"breaking: ..."`.
pub fn classify(commit: &str) -> Result<(Change, &str), String> {
    if let Some(msg) = commit.strip_prefix("fix: ") {
        Ok((Change::Fix, msg))
    } else if let Some(msg) = commit.strip_prefix("feat: ") {
        Ok((Change::Feature, msg))
    } else if let Some(msg) = commit.strip_prefix("breaking: ") {
        Ok((Change::Breaking, msg))
    } else {
        Err(format!("unknown commit: {commit}"))
    }
}

/// The next version after a change of kind `change`.
pub fn bump(v: Version, change: Change) -> Version {
    match (change, v.major) {
        (Change::Breaking, 0) => Version { minor: v.minor + 1, patch: 0, ..v },
        (Change::Breaking, _) => Version { major: v.major + 1, minor: 0, patch: 0 },
        (Change::Feature, 0) | (Change::Fix, _) => Version { patch: v.patch + 1, ..v },
        (Change::Feature, _) => Version { minor: v.minor + 1, patch: 0, ..v },
    }
}

fn tag(change: Change) -> &'static str {
    match change {
        Change::Fix => "fix",
        Change::Feature => "feat",
        Change::Breaking => "breaking",
    }
}

/// The new version and its changelog.
pub fn release(v: Version, commits: &[&str]) -> Result<(Version, String), String> {
    let changes = commits.iter().map(|c| classify(c)).collect::<Result<Vec<_>, _>>()?;
    let biggest = changes.iter().map(|(c, _)| *c).max().ok_or("nothing to release")?;
    let next = bump(v, biggest);
    let mut log = format!("## {next}");
    for (change, msg) in &changes {
        log.push_str(&format!("\n- [{}] {msg}", tag(*change)));
    }
    Ok((next, log))
}
