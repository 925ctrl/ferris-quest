/// The first letter of every non-empty word.
pub fn initials(words: &[&str]) -> String {
    let mut result = String::new();
    for word in words {
        if let Some(c) = word.chars().next() {
            result.push(c);
        }
    }
    result
}
