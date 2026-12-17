/// Everything before the first space, or the whole text if there is none.
pub fn first_word(text: &str) -> &str {
    for (i, c) in text.char_indices() {
        if c == ' ' {
            return &text[..i];
        }
    }
    text
}
