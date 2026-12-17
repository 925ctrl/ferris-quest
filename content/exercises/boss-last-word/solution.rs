/// Everything after the last space, or the whole text if there is none.
pub fn last_word(text: &str) -> &str {
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if c == ' ' {
            start = i + 1;
        }
    }
    &text[start..]
}
