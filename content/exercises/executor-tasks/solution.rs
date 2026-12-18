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
        Executor { queue: VecDeque::new() }
    }

    pub fn spawn(&mut self, task: impl Future<Output = ()> + 'static) {
        self.queue.push_back(Box::pin(task));
    }

    /// How many tasks are waiting.
    pub fn pending(&self) -> usize {
        self.queue.len()
    }

    /// Polls the tasks in turns until all are done; returns how many polls it made.
    pub fn run(&mut self) -> usize {
        let mut cx = Context::from_waker(Waker::noop());
        let mut polls = 0;
        while let Some(mut task) = self.queue.pop_front() {
            polls += 1;
            if task.as_mut().poll(&mut cx).is_pending() {
                self.queue.push_back(task);
            }
        }
        polls
    }
}

/// Waits for every future, polling them in turns; results in list order.
pub async fn join_all<T>(futures: Vec<Pin<Box<dyn Future<Output = T>>>>) -> Vec<T> {
    let mut futures = futures;
    let mut results: Vec<Option<T>> = futures.iter().map(|_| None).collect();
    poll_fn(|cx| {
        for (future, result) in futures.iter_mut().zip(results.iter_mut()) {
            if result.is_none() {
                if let Poll::Ready(value) = future.as_mut().poll(cx) {
                    *result = Some(value);
                }
            }
        }
        if results.iter().all(Option::is_some) {
            Poll::Ready(results.iter_mut().map(|r| r.take().unwrap()).collect())
        } else {
            Poll::Pending
        }
    })
    .await
}
