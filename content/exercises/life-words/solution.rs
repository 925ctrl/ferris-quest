/// The longer text (`a` on a tie).
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// The longest word (the first one on a tie).
pub fn longest_word<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut best = *words.first()?;
    for &word in words {
        if word.len() > best.len() {
            best = word;
        }
    }
    Some(best)
}

/// `text` without `prefix` at the start, if it was there.
pub fn after_prefix<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}
