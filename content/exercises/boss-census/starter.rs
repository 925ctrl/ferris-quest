use std::collections::HashMap;
use std::thread;

/// How many times each word appears in all the texts, counted on `workers` threads.
pub fn word_frequencies(texts: &[&str], workers: usize) -> HashMap<String, usize> {
    // Your code here
    todo!("count {texts:?} with {workers} workers from {:?}", thread::current().id())
}

/// The `n` most repeated words, most first, alphabetical on a tie.
pub fn top_words(frequencies: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    // Your code here
    todo!("top {n} of {frequencies:?}")
}
