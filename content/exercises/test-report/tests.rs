#[cfg(test)]
mod tests {
    use super::*;

    const OUTPUT: &str = "
running 4 tests
test tests::shares_evenly ... ok
test tests::slow_check ... ignored
test tests::reads_levels ... FAILED
    test tests::empty_crew_panics ... ok

failures:
    tests::reads_levels

test result: FAILED. 2 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out
";

    #[test]
    fn counts_results() {
        let s = summarize(OUTPUT);
        assert_eq!((s.passed, s.failed, s.ignored), (2, 1, 1));
    }

    #[test]
    fn lists_failures() {
        assert_eq!(summarize(OUTPUT).failures, vec!["tests::reads_levels"]);
    }

    #[test]
    fn skips_other_lines() {
        let s = summarize("running 4 tests\ntest result: ok. 4 passed\nfailures:\n");
        assert_eq!(s, Summary::default());
    }

    #[test]
    fn empty_output() {
        assert_eq!(summarize(""), Summary::default());
    }

    #[test]
    fn writes_verdict() {
        assert_eq!(verdict(&summarize(OUTPUT)), "test result: FAILED. 2 passed; 1 failed; 1 ignored");
        let ok = Summary { passed: 3, ..Summary::default() };
        assert_eq!(verdict(&ok), "test result: ok. 3 passed; 0 failed; 0 ignored");
    }
}
