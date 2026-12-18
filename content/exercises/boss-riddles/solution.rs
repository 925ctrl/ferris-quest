#[derive(Debug, PartialEq)]
pub struct Riddle<'a> {
    pub question: &'a str,
    pub answer: &'a str,
}

/// Reads "question? answer", borrowing both parts from `line`.
pub fn parse_riddle<'a>(line: &'a str) -> Option<Riddle<'a>> {
    let (question, answer) = line.split_once('?')?;
    let question = question.trim();
    let answer = answer.trim();
    if question.is_empty() || answer.is_empty() {
        return None;
    }
    Some(Riddle { question, answer })
}

pub trait Guardian {
    fn name(&self) -> String;

    fn accepts(&self, riddle: &Riddle, reply: &str) -> bool {
        reply.trim().eq_ignore_ascii_case(riddle.answer)
    }
}

pub struct Sphinx;
pub struct Owl;
pub struct Troll;

impl Guardian for Sphinx {
    fn name(&self) -> String {
        String::from("Sphinx")
    }
}

impl Guardian for Owl {
    fn name(&self) -> String {
        String::from("Owl")
    }

    fn accepts(&self, riddle: &Riddle, reply: &str) -> bool {
        reply == riddle.answer
    }
}

impl Guardian for Troll {
    fn name(&self) -> String {
        String::from("Troll")
    }

    fn accepts(&self, riddle: &Riddle, reply: &str) -> bool {
        reply.to_lowercase().contains(&riddle.answer.to_lowercase())
    }
}

/// The names of the guards who accept `reply`, in order.
pub fn convinced(council: &[Box<dyn Guardian>], riddle: &Riddle, reply: &str) -> Vec<String> {
    council
        .iter()
        .filter(|g| g.accepts(riddle, reply))
        .map(|g| g.name())
        .collect()
}
