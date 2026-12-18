#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn runs_ready_future() {
        assert_eq!(block_on(async { 7 }), 7);
    }

    #[test]
    fn yields_and_finishes() {
        let result = block_on(async {
            yield_now().await;
            yield_now().await;
            "done"
        });
        assert_eq!(result, "done");
    }

    #[test]
    fn yield_is_pending_once() {
        let mut future = pin!(yield_now());
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(future.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(()));
    }

    #[test]
    fn sleeps_until_woken() {
        let polls = Arc::new(AtomicUsize::new(0));
        let done = Arc::new(Mutex::new(false));
        let counter = Arc::clone(&polls);
        let mut started = false;
        let future = poll_fn(move |cx| {
            counter.fetch_add(1, Ordering::SeqCst);
            if *done.lock().unwrap() {
                return Poll::Ready(5);
            }
            if !started {
                started = true;
                let done = Arc::clone(&done);
                let waker = cx.waker().clone();
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(30));
                    *done.lock().unwrap() = true;
                    waker.wake();
                });
            }
            Poll::Pending
        });
        assert_eq!(block_on(future), 5);
        assert!(polls.load(Ordering::SeqCst) <= 3, "polled {} times", polls.load(Ordering::SeqCst));
    }
}
