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
        Ferry {
            stops: stops.iter().map(|s| s.to_string()).collect(),
            pos: 0,
            forward: true,
            log: Rc::clone(log),
        }
    }
}

impl Iterator for Ferry {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        if self.stops.is_empty() {
            return None;
        }
        let stop = self.stops[self.pos].clone();
        self.log.borrow_mut().push(stop.clone());
        if self.stops.len() > 1 {
            if self.forward && self.pos + 1 == self.stops.len() {
                self.forward = false;
            } else if !self.forward && self.pos == 0 {
                self.forward = true;
            }
            if self.forward {
                self.pos += 1;
            } else {
                self.pos -= 1;
            }
        }
        Some(stop)
    }
}

/// How many times `stop` appears in the log.
pub fn visits(log: &Rc<RefCell<Vec<String>>>, stop: &str) -> usize {
    log.borrow().iter().filter(|s| s.as_str() == stop).count()
}
