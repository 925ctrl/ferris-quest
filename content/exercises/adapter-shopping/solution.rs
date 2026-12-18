/// The clean, lowercase items of a note, skipping blank lines and # comments.
pub fn shopping_list(note: &str) -> Vec<String> {
    note.lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.to_lowercase())
        .collect()
}

/// How many items have at least `min` letters.
pub fn count_long(items: &[String], min: usize) -> usize {
    items.iter().filter(|item| item.chars().count() >= min).count()
}
