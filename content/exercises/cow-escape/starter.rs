use std::borrow::Cow;

/// Escapes `<`, `>`, `&` and `"`; borrows `text` when there is nothing to escape.
pub fn escape_html(text: &str) -> Cow<'_, str> {
    // Your code here: this version always copies
    Cow::Owned(text.to_string())
}
