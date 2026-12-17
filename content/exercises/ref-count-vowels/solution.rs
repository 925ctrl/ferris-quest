/// How many of a, e, i, o, u the text has.
pub fn count_vowels(text: &str) -> usize {
    let mut count = 0;
    for c in text.chars() {
        if c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u' {
            count += 1;
        }
    }
    count
}
