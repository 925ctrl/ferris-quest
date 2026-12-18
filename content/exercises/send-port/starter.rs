use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

#[derive(Clone)]
pub struct GuardLog {
    entries: Rc<RefCell<Vec<String>>>,
}

impl GuardLog {
    pub fn new() -> Self {
        GuardLog { entries: Rc::new(RefCell::new(Vec::new())) }
    }

    pub fn record(&self, guard: &str, event: &str) {
        self.entries.borrow_mut().push(format!("{guard}: {event}"));
    }

    /// A copy of every entry, in arrival order.
    pub fn entries(&self) -> Vec<String> {
        self.entries.borrow().clone()
    }

    pub fn count_for(&self, guard: &str) -> usize {
        let prefix = format!("{guard}: ");
        self.entries.borrow().iter().filter(|e| e.starts_with(&prefix)).count()
    }
}

/// One thread per guard, each writing "round 1" up to "round <rounds>".
pub fn night_watch(log: &GuardLog, guards: &[&str], rounds: u32) {
    // Your code here
    todo!("{guards:?} watch {rounds} rounds, {} entries so far, from {:?}", log.entries().len(), thread::current().id())
}
