#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

/// Reads `"MAJOR.MINOR.PATCH"`.
pub fn parse(text: &str) -> Option<Version> {
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some(Version {
        major: parts[0].parse().ok()?,
        minor: parts[1].parse().ok()?,
        patch: parts[2].parse().ok()?,
    })
}

/// Whether `v` meets the caret requirement `req`.
pub fn matches(req: Version, v: Version) -> bool {
    if v < req {
        return false;
    }
    if req.major > 0 {
        v.major == req.major
    } else if req.minor > 0 {
        v.major == 0 && v.minor == req.minor
    } else {
        v == req
    }
}

/// The newest version in `available` that meets `req`.
pub fn newest(req: Version, available: &[Version]) -> Option<Version> {
    available.iter().copied().filter(|v| matches(req, *v)).max()
}
