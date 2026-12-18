use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

/// What the senders and the receiver share.
pub struct Inner<T> {
    pub queue: VecDeque<T>,
    pub senders: usize,
    pub waker: Option<Waker>,
}

pub struct Sender<T> {
    shared: Rc<RefCell<Inner<T>>>,
}

pub struct Receiver<T> {
    shared: Rc<RefCell<Inner<T>>>,
}

/// A single-thread async channel with one sender.
pub fn mailbox<T>() -> (Sender<T>, Receiver<T>) {
    let shared = Rc::new(RefCell::new(Inner { queue: VecDeque::new(), senders: 1, waker: None }));
    (Sender { shared: Rc::clone(&shared) }, Receiver { shared })
}

impl<T> Sender<T> {
    /// Leaves `value` in the box and wakes the receiver if it is waiting.
    pub fn send(&self, value: T) {
        let mut inner = self.shared.borrow_mut();
        inner.queue.push_back(value);
        if let Some(waker) = inner.waker.take() {
            waker.wake();
        }
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.shared.borrow_mut().senders += 1;
        Sender { shared: Rc::clone(&self.shared) }
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut inner = self.shared.borrow_mut();
        inner.senders -= 1;
        if inner.senders == 0 {
            if let Some(waker) = inner.waker.take() {
                waker.wake();
            }
        }
    }
}

impl<T> Receiver<T> {
    /// Next message; `None` once the box is empty and every sender is gone.
    pub async fn recv(&mut self) -> Option<T> {
        poll_fn(|cx| {
            let mut inner = self.shared.borrow_mut();
            if let Some(value) = inner.queue.pop_front() {
                Poll::Ready(Some(value))
            } else if inner.senders == 0 {
                Poll::Ready(None)
            } else {
                inner.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }

    /// How many messages are waiting.
    pub fn pending(&self) -> usize {
        self.shared.borrow().queue.len()
    }
}
