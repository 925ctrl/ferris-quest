#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

/// Reads `"MAJOR.MINOR.PATCH"`.
pub fn parse(text: &str) -> Option<Version> {
    // Your code here
    todo!("parse {text}")
}

/// Whether `v` meets the caret requirement `req`.
pub fn matches(req: Version, v: Version) -> bool {
    // Your code here
    todo!("does {v:?} match {req:?}?")
}

/// The newest version in `available` that meets `req`.
pub fn newest(req: Version, available: &[Version]) -> Option<Version> {
    // Your code here
    todo!("newest for {req:?} in {available:?}")
}
