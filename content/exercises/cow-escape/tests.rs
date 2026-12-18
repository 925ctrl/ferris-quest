#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_tags() {
        assert_eq!(escape_html("<b>"), "&lt;b&gt;");
    }

    #[test]
    fn escapes_ampersand_and_quotes() {
        assert_eq!(escape_html("Tom & \"Ferris\""), "Tom &amp; &quot;Ferris&quot;");
    }

    #[test]
    fn borrows_clean_text() {
        assert!(matches!(escape_html("just words"), Cow::Borrowed("just words")));
        assert!(matches!(escape_html(""), Cow::Borrowed("")));
    }

    #[test]
    fn owns_changed_text() {
        assert!(matches!(escape_html("1 < 2"), Cow::Owned(_)));
    }
}
