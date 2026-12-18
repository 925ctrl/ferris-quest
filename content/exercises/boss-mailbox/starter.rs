use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::task::Waker;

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
        // Your code here
        let _ = value;
        todo!("{} messages waiting", self.shared.borrow().queue.len())
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        // Your code here
        todo!("{} senders so far", self.shared.borrow().senders)
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        // Your code here
        let _ = &self.shared;
    }
}

impl<T> Receiver<T> {
    /// Next message; `None` once the box is empty and every sender is gone.
    pub async fn recv(&mut self) -> Option<T> {
        // Your code here
        todo!("waker stored: {}", self.shared.borrow().waker.is_some())
    }

    /// How many messages are waiting.
    pub fn pending(&self) -> usize {
        // Your code here
        todo!()
    }
}
