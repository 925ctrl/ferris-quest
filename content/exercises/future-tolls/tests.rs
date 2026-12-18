#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::Wake;

    struct CountingWaker(AtomicUsize);

    impl Wake for CountingWaker {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn ready_at_once() {
        let mut cx = Context::from_waker(Waker::noop());
        let mut t = toll(0);
        assert_eq!(Pin::new(&mut t).poll(&mut cx), Poll::Ready(1));
    }

    #[test]
    fn pending_then_ready() {
        let mut cx = Context::from_waker(Waker::noop());
        let mut t = toll(2);
        assert_eq!(Pin::new(&mut t).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut t).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut t).poll(&mut cx), Poll::Ready(3));
    }

    #[test]
    fn wakes_before_pending() {
        let counter = Arc::new(CountingWaker(AtomicUsize::new(0)));
        let waker = Waker::from(Arc::clone(&counter));
        let mut cx = Context::from_waker(&waker);
        let mut t = toll(3);
        while Pin::new(&mut t).poll(&mut cx).is_pending() {}
        assert_eq!(counter.0.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn journey_adds_polls() {
        assert_eq!(block_on(journey(&[0, 2, 1])), 6);
        assert_eq!(block_on(journey(&[])), 0);
    }
}
