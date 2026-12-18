#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::pin::pin;
    use std::task::{Context, Waker};

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
                return value;
            }
        }
    }

    async fn after(pauses: u32, value: &'static str) -> &'static str {
        for _ in 0..pauses {
            yield_now().await;
        }
        value
    }

    #[test]
    fn race_picks_faster() {
        assert_eq!(block_on(race(after(3, "slow"), after(1, "fast"))), Winner::Second("fast"));
        assert_eq!(block_on(race(after(1, "fast"), after(3, "slow"))), Winner::First("fast"));
        assert_eq!(block_on(race(async { 5 }, after(2, "late"))), Winner::First(5));
    }

    #[test]
    fn race_tie_goes_first() {
        assert_eq!(block_on(race(after(2, "a"), after(2, "b"))), Winner::First("a"));
    }

    #[test]
    fn loser_is_cancelled() {
        let log = RefCell::new(Vec::new());
        let slow = async {
            log.borrow_mut().push("slow starts");
            after(5, "").await;
            log.borrow_mut().push("slow ends");
        };
        let fast = async {
            log.borrow_mut().push("fast starts");
            after(1, "").await;
            log.borrow_mut().push("fast ends");
        };
        assert_eq!(block_on(race(slow, fast)), Winner::Second(()));
        assert_eq!(*log.borrow(), vec!["slow starts", "fast starts", "fast ends"]);
    }

    #[test]
    fn budget_enough() {
        assert_eq!(block_on(with_budget(4, after(3, "made it"))), Some("made it"));
        assert_eq!(block_on(with_budget(10, async { 1 })), Some(1));
    }

    #[test]
    fn budget_runs_out() {
        assert_eq!(block_on(with_budget(3, after(3, "too slow"))), None);
        let polled = Cell::new(false);
        let watched = poll_fn(|_| {
            polled.set(true);
            Poll::Ready(9)
        });
        assert_eq!(block_on(with_budget(0, watched)), None);
        assert!(!polled.get());
    }
}
