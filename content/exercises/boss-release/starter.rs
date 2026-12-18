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
        // Your code here
        todo!("show {self:?} in {f:?}")
    }
}

/// Reads `"fix: ..."`, `"feat: ..."` or `"breaking: ..."`.
pub fn classify(commit: &str) -> Result<(Change, &str), String> {
    // Your code here
    todo!("classify {commit}")
}

/// The next version after a change of kind `change`.
pub fn bump(v: Version, change: Change) -> Version {
    // Your code here
    todo!("bump {v:?} for {change:?}")
}

/// The new version and its changelog.
pub fn release(v: Version, commits: &[&str]) -> Result<(Version, String), String> {
    // Your code here
    todo!("release {v:?} with {commits:?}")
}
