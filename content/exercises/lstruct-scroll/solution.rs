pub struct Scroll<'a> {
    pub text: &'a str,
}

impl<'a> Scroll<'a> {
    pub fn new(text: &'a str) -> Self {
        Scroll { text }
    }

    /// The first line, trimmed ("" if there is none).
    pub fn title(&self) -> &'a str {
        self.text.lines().next().unwrap_or("").trim()
    }

    /// The lines that contain `word`, in order.
    pub fn lines_with(&self, word: &str) -> Vec<&'a str> {
        self.text.lines().filter(|l| l.contains(word)).collect()
    }

    /// The longest line (the first one on a tie).
    pub fn longest_line(&self) -> Option<&'a str> {
        let mut best = self.text.lines().next()?;
        for line in self.text.lines() {
            if line.len() > best.len() {
                best = line;
            }
        }
        Some(best)
    }
}
