#[derive(Debug, PartialEq)]
pub struct Riddle<'a> {
    pub question: &'a str,
    pub answer: &'a str,
}

/// Reads "question? answer", borrowing both parts from `line`.
pub fn parse_riddle<'a>(line: &'a str) -> Option<Riddle<'a>> {
    // Your code here
    todo!("read {line}")
}

pub trait Guardian {
    fn name(&self) -> String;

    fn accepts(&self, riddle: &Riddle, reply: &str) -> bool {
        // Your code here
        todo!("does {reply} answer {}?", riddle.question)
    }
}

pub struct Sphinx;
pub struct Owl;
pub struct Troll;

// Your code here: impl Guardian for Sphinx, Owl and Troll

/// The names of the guards who accept `reply`, in order.
pub fn convinced(council: &[Box<dyn Guardian>], riddle: &Riddle, reply: &str) -> Vec<String> {
    // Your code here
    todo!("ask {} guards about {reply} for {}", council.len(), riddle.question)
}
