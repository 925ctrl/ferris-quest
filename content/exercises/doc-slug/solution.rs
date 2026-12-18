/// Turns a title into a URL slug.
///
/// Letters and digits are kept, in lowercase. Every run of other characters
/// becomes a single `-`, and the slug never starts or ends with `-`.
///
/// # Examples
///
/// ```text
/// slugify("Hello, World!")  == "hello-world"
/// slugify("  Rust 2024  ")  == "rust-2024"
/// slugify("!!!")            == ""
/// ```
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars() {
        if c.is_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

/// Minutes needed to read `text` at `words_per_minute`, rounded up.
///
/// Words are separated by whitespace. An empty text takes 0 minutes.
///
/// # Panics
///
/// Panics with `"words_per_minute must be positive"` if `words_per_minute` is 0.
pub fn reading_minutes(text: &str, words_per_minute: usize) -> usize {
    assert!(words_per_minute > 0, "words_per_minute must be positive");
    text.split_whitespace().count().div_ceil(words_per_minute)
}

/// The first `max_words` words of `text`, joined by single spaces.
///
/// If some words were left out, `...` is added at the end.
///
/// # Examples
///
/// ```text
/// excerpt("the quick brown fox", 2)  == "the quick..."
/// excerpt("short  text", 5)          == "short text"
/// ```
pub fn excerpt(text: &str, max_words: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.len() > max_words {
        format!("{}...", words[..max_words].join(" "))
    } else {
        words.join(" ")
    }
}
