#[cfg(test)]
mod tests {
    use super::*;
    use std::future::poll_fn;
    use std::pin::{Pin, pin};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll, Wake};

    struct CountingWaker(AtomicUsize);

    impl Wake for CountingWaker {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn counting() -> (Arc<CountingWaker>, Waker) {
        let counter = Arc::new(CountingWaker(AtomicUsize::new(0)));
        let waker = Waker::from(Arc::clone(&counter));
        (counter, waker)
    }

    fn yield_now() -> impl Future<Output = ()> {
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

    /// Polls `rx.recv()` once.
    fn poll_recv<T>(rx: &mut Receiver<T>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        pin!(rx.recv()).as_mut().poll(cx)
    }

    #[test]
    fn delivers_in_order() {
        let (tx, mut rx) = mailbox();
        tx.send("first");
        tx.send("second");
        assert_eq!(rx.pending(), 2);
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Ready(Some("first")));
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Ready(Some("second")));
    }

    #[test]
    fn waits_and_is_woken() {
        let (tx, mut rx) = mailbox::<u32>();
        let (counter, waker) = counting();
        let mut cx = Context::from_waker(&waker);
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Pending);
        assert_eq!(counter.0.load(Ordering::SeqCst), 0);
        tx.send(7);
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Ready(Some(7)));
    }

    #[test]
    fn ends_when_senders_gone() {
        let (tx, mut rx) = mailbox::<u32>();
        let tx2 = tx.clone();
        tx.send(1);
        drop(tx);
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Ready(Some(1)));
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Pending, "tx2 is still alive");
        drop(tx2);
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Ready(None));
    }

    #[test]
    fn last_drop_wakes_receiver() {
        let (tx, mut rx) = mailbox::<u32>();
        let tx2 = tx.clone();
        let (counter, waker) = counting();
        let mut cx = Context::from_waker(&waker);
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Pending);
        drop(tx);
        assert_eq!(counter.0.load(Ordering::SeqCst), 0, "a sender is still alive");
        drop(tx2);
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);
        assert_eq!(poll_recv(&mut rx, &mut cx), Poll::Ready(None));
    }

    #[test]
    fn works_between_tasks() {
        let (tx, mut rx) = mailbox::<String>();
        let received = Rc::new(RefCell::new(Vec::new()));
        let mut queue: VecDeque<Pin<Box<dyn Future<Output = ()>>>> = VecDeque::new();
        let sink = Rc::clone(&received);
        queue.push_back(Box::pin(async move {
            while let Some(message) = rx.recv().await {
                sink.borrow_mut().push(message);
            }
            sink.borrow_mut().push(String::from("closed"));
        }));
        for name in ["north", "south"] {
            let tx = tx.clone();
            queue.push_back(Box::pin(async move {
                for n in 1..=2 {
                    tx.send(format!("{name}{n}"));
                    yield_now().await;
                }
            }));
        }
        drop(tx);
        let mut cx = Context::from_waker(Waker::noop());
        let mut rounds = 0;
        while let Some(mut task) = queue.pop_front() {
            rounds += 1;
            assert!(rounds < 100, "the receiver never finished");
            if task.as_mut().poll(&mut cx).is_pending() {
                queue.push_back(task);
            }
        }
        assert_eq!(*received.borrow(), vec!["north1", "south1", "north2", "south2", "closed"]);
    }
}
