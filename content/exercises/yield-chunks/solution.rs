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

/// Adds up `numbers`, yielding after every `every` numbers (never if `every` is 0).
pub async fn tally(numbers: &[u64], every: usize) -> u64 {
    let mut total = 0;
    for (i, n) in numbers.iter().enumerate() {
        total += n;
        if every > 0 && (i + 1) % every == 0 {
            yield_now().await;
        }
    }
    total
}

/// Tallies each group in order.
pub async fn tally_all(groups: &[Vec<u64>], every: usize) -> Vec<u64> {
    let mut sums = Vec::new();
    for group in groups {
        sums.push(tally(group, every).await);
    }
    sums
}
