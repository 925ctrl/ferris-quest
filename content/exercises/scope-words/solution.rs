use std::thread;

/// Word count of each text, each one counted on its own thread.
pub fn word_counts(texts: &[&str]) -> Vec<usize> {
    thread::scope(|s| {
        let handles: Vec<_> = texts
            .iter()
            .map(|text| s.spawn(move || text.split_whitespace().count()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Uppercases every line, splitting the work into `parts` pieces.
pub fn uppercase_all(lines: &mut [String], parts: usize) {
    let size = lines.len().div_ceil(parts.max(1)).max(1);
    thread::scope(|s| {
        for part in lines.chunks_mut(size) {
            s.spawn(move || {
                for line in part {
                    *line = line.to_uppercase();
                }
            });
        }
    });
}
