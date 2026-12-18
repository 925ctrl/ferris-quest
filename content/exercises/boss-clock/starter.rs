use std::cell::Cell;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};

/// A virtual clock: time only moves when the executor says so.
#[derive(Clone)]
pub struct Clock {
    now: Rc<Cell<u64>>,
}

/// Ready once the clock reaches `deadline`.
pub struct Sleep {
    clock: Clock,
    deadline: u64,
}

pub type Task = Pin<Box<dyn Future<Output = ()>>>;

impl Clock {
    pub fn new() -> Self {
        Clock { now: Rc::new(Cell::new(0)) }
    }

    pub fn now(&self) -> u64 {
        self.now.get()
    }

    /// A future that finishes `ticks` ticks from now.
    pub fn sleep(&self, ticks: u64) -> Sleep {
        // Your code here
        todo!("wake up at {} + {ticks}", self.now())
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        // Your code here
        todo!("is {} past {}?", self.clock.now(), self.deadline)
    }
}

/// Polls every task once per round, in order; after a round with tasks left, the clock moves one tick.
/// Returns the time when the last task finished.
pub fn run(clock: &Clock, tasks: Vec<Task>) -> u64 {
    // Your code here
    todo!("run {} tasks from {}", tasks.len(), clock.now())
}

/// `Some(value)` if `future` finishes within `ticks`; `None` (cancelling it) otherwise.
pub async fn timeout<F: Future>(clock: &Clock, ticks: u64, future: F) -> Option<F::Output> {
    // Your code here
    let _ = future;
    todo!("give it {ticks} ticks from {}", clock.now())
}
