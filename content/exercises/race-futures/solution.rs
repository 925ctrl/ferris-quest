use std::future::poll_fn;
use std::pin::pin;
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
    let mut a = pin!(a);
    let mut b = pin!(b);
    poll_fn(|cx| {
        if let Poll::Ready(value) = a.as_mut().poll(cx) {
            return Poll::Ready(Winner::First(value));
        }
        if let Poll::Ready(value) = b.as_mut().poll(cx) {
            return Poll::Ready(Winner::Second(value));
        }
        Poll::Pending
    })
    .await
}

/// Gives `future` at most `budget` polls.
pub async fn with_budget<F: Future>(budget: u32, future: F) -> Option<F::Output> {
    let mut future = pin!(future);
    let mut left = budget;
    poll_fn(|cx| {
        if left == 0 {
            return Poll::Ready(None);
        }
        left -= 1;
        future.as_mut().poll(cx).map(Some)
    })
    .await
}
