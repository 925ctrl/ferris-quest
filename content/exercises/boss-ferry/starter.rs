use std::cell::RefCell;
use std::rc::Rc;

pub struct Ferry {
    stops: Vec<String>,
    pos: usize,
    forward: bool,
    log: Rc<RefCell<Vec<String>>>,
}

impl Ferry {
    pub fn new(stops: &[&str], log: &Rc<RefCell<Vec<String>>>) -> Self {
        // Your code here
        todo!("a ferry for {stops:?} logging into {:?}", log.borrow())
    }
}

impl Iterator for Ferry {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        // Your code here
        todo!(
            "stop {} of {:?}, forward: {}, log: {:?}",
            self.pos,
            self.stops,
            self.forward,
            self.log.borrow()
        )
    }
}

/// How many times `stop` appears in the log.
pub fn visits(log: &Rc<RefCell<Vec<String>>>, stop: &str) -> usize {
    // Your code here
    todo!("count {stop} in {:?}", log.borrow())
}
