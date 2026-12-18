use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
pub struct GuardLog {
    entries: Arc<Mutex<Vec<String>>>,
}

impl GuardLog {
    pub fn new() -> Self {
        GuardLog { entries: Arc::new(Mutex::new(Vec::new())) }
    }

    pub fn record(&self, guard: &str, event: &str) {
        self.entries.lock().unwrap().push(format!("{guard}: {event}"));
    }

    /// A copy of every entry, in arrival order.
    pub fn entries(&self) -> Vec<String> {
        self.entries.lock().unwrap().clone()
    }

    pub fn count_for(&self, guard: &str) -> usize {
        let prefix = format!("{guard}: ");
        self.entries.lock().unwrap().iter().filter(|e| e.starts_with(&prefix)).count()
    }
}

/// One thread per guard, each writing "round 1" up to "round <rounds>".
pub fn night_watch(log: &GuardLog, guards: &[&str], rounds: u32) {
    let handles: Vec<_> = guards
        .iter()
        .map(|guard| {
            let log = log.clone();
            let guard = guard.to_string();
            thread::spawn(move || {
                for r in 1..=rounds {
                    log.record(&guard, &format!("round {r}"));
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
}
