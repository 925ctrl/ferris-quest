#[cfg(test)]
mod tests {
    use super::*;

    fn v(major: u64, minor: u64, patch: u64) -> Version {
        Version { major, minor, patch }
    }

    #[test]
    fn displays_versions() {
        assert_eq!(v(1, 4, 2).to_string(), "1.4.2");
        assert_eq!(format!("v{}", v(0, 10, 0)), "v0.10.0");
    }

    #[test]
    fn classifies_commits() {
        assert_eq!(classify("feat: new saw"), Ok((Change::Feature, "new saw")));
        assert_eq!(classify("fix: loose nut"), Ok((Change::Fix, "loose nut")));
        assert_eq!(classify("breaking: new format"), Ok((Change::Breaking, "new format")));
        assert_eq!(classify("oops"), Err(String::from("unknown commit: oops")));
    }

    #[test]
    fn bumps_stable() {
        assert_eq!(bump(v(1, 4, 2), Change::Fix), v(1, 4, 3));
        assert_eq!(bump(v(1, 4, 2), Change::Feature), v(1, 5, 0));
        assert_eq!(bump(v(1, 4, 2), Change::Breaking), v(2, 0, 0));
    }

    #[test]
    fn bumps_below_one() {
        assert_eq!(bump(v(0, 3, 1), Change::Fix), v(0, 3, 2));
        assert_eq!(bump(v(0, 3, 1), Change::Feature), v(0, 3, 2));
        assert_eq!(bump(v(0, 3, 1), Change::Breaking), v(0, 4, 0));
    }

    #[test]
    fn writes_release() {
        let (next, log) = release(v(1, 4, 2), &["fix: loose nut", "feat: new saw"]).unwrap();
        assert_eq!(next, v(1, 5, 0));
        assert_eq!(log, "## 1.5.0\n- [fix] loose nut\n- [feat] new saw");
    }

    #[test]
    fn refuses_bad_releases() {
        assert_eq!(release(v(1, 0, 0), &[]), Err(String::from("nothing to release")));
        assert_eq!(release(v(1, 0, 0), &["fix: a", "wip"]), Err(String::from("unknown commit: wip")));
    }
}
