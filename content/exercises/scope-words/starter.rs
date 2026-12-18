use std::thread;

/// Word count of each text, each one counted on its own thread.
pub fn word_counts(texts: &[&str]) -> Vec<usize> {
    // Your code here
    todo!("count {texts:?} on {:?}", thread::current().id())
}

/// Uppercases every line, splitting the work into `parts` pieces.
pub fn uppercase_all(lines: &mut [String], parts: usize) {
    // Your code here
    todo!("uppercase {lines:?} in {parts} parts")
}
