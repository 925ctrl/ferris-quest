use std::cell::Cell;
use std::future::poll_fn;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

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
        Sleep { clock: self.clone(), deadline: self.now() + ticks }
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.clock.now() >= self.deadline { Poll::Ready(()) } else { Poll::Pending }
    }
}

/// Polls every task once per round, in order; after a round with tasks left, the clock moves one tick.
/// Returns the time when the last task finished.
pub fn run(clock: &Clock, tasks: Vec<Task>) -> u64 {
    let mut tasks = tasks;
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        tasks.retain_mut(|task| task.as_mut().poll(&mut cx).is_pending());
        if tasks.is_empty() {
            return clock.now();
        }
        clock.now.set(clock.now() + 1);
    }
}

/// `Some(value)` if `future` finishes within `ticks`; `None` (cancelling it) otherwise.
pub async fn timeout<F: Future>(clock: &Clock, ticks: u64, future: F) -> Option<F::Output> {
    let mut future = pin!(future);
    let mut limit = pin!(clock.sleep(ticks));
    poll_fn(|cx| {
        if let Poll::Ready(value) = future.as_mut().poll(cx) {
            return Poll::Ready(Some(value));
        }
        if limit.as_mut().poll(cx).is_ready() {
            return Poll::Ready(None);
        }
        Poll::Pending
    })
    .await
}
