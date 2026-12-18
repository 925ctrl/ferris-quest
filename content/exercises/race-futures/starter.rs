use std::future::poll_fn;
use std::task::Poll;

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

#[derive(Debug, PartialEq)]
pub enum Winner<A, B> {
    First(A),
    Second(B),
}

/// Polls `a` then `b` each turn; the first to finish wins.
pub async fn race<A: Future, B: Future>(a: A, b: B) -> Winner<A::Output, B::Output> {
    // Your code here
    let _ = (a, b);
    todo!()
}

/// Gives `future` at most `budget` polls.
pub async fn with_budget<F: Future>(budget: u32, future: F) -> Option<F::Output> {
    // Your code here
    let _ = future;
    todo!("only {budget} polls")
}
