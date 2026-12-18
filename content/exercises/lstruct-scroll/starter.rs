pub struct Scroll<'a> {
    pub text: &'a str,
}

impl<'a> Scroll<'a> {
    pub fn new(text: &'a str) -> Self {
        Scroll { text }
    }

    // Your code here: title, lines_with and longest_line.
    // Their results come from self.text, not from self: think about the lifetimes.
}
