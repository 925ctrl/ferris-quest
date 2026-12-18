use std::collections::HashMap;
use std::thread;

fn count_words(texts: &[&str]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for text in texts {
        for word in text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()) {
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }
    counts
}

/// How many times each word appears in all the texts, counted on `workers` threads.
pub fn word_frequencies(texts: &[&str], workers: usize) -> HashMap<String, usize> {
    let size = texts.len().div_ceil(workers.max(1)).max(1);
    let partials: Vec<HashMap<String, usize>> = thread::scope(|s| {
        let handles: Vec<_> = texts.chunks(size).map(|part| s.spawn(move || count_words(part))).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut total = HashMap::new();
    for partial in partials {
        for (word, n) in partial {
            *total.entry(word).or_insert(0) += n;
        }
    }
    total
}

/// The `n` most repeated words, most first, alphabetical on a tie.
pub fn top_words(frequencies: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut ranked: Vec<(String, usize)> = frequencies.iter().map(|(w, c)| (w.clone(), *c)).collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked.truncate(n);
    ranked
}
