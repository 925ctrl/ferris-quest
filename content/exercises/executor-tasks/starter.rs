use std::collections::VecDeque;
use std::future::poll_fn;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// Pending once (waking itself), then ready.
pub fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
}

pub type Task = Pin<Box<dyn Future<Output = ()>>>;

pub struct Executor {
    queue: VecDeque<Task>,
}

impl Executor {
    pub fn new() -> Self {
        // Your code here
        todo!()
    }

    pub fn spawn(&mut self, task: impl Future<Output = ()> + 'static) {
        // Your code here
        let _task = task;
        todo!("queue it after {} tasks", self.queue.len())
    }

    /// How many tasks are waiting.
    pub fn pending(&self) -> usize {
        // Your code here
        todo!()
    }

    /// Polls the tasks in turns until all are done; returns how many polls it made.
    pub fn run(&mut self) -> usize {
        // Your code here
        todo!("run with {:?}", Context::from_waker(Waker::noop()))
    }
}

/// Waits for every future, polling them in turns; results in list order.
pub async fn join_all<T>(futures: Vec<Pin<Box<dyn Future<Output = T>>>>) -> Vec<T> {
    // Your code here
    todo!("join {} futures", futures.len())
}
