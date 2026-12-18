use std::future::poll_fn;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

/// Waking it unparks the thread that runs the future.
pub struct ThreadWaker(pub Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        // Your code here
        todo!("wake {:?}", self.0.name())
    }
}

/// Runs `future` to the end, sleeping while it is pending.
pub fn block_on<F: Future>(future: F) -> F::Output {
    // Your code here
    let _future = pin!(future);
    todo!("poll it from {:?}", thread::current().id())
}

/// Pending once (waking itself), then ready.
pub fn yield_now() -> impl Future<Output = ()> {
    // Your code here
    poll_fn(|cx: &mut Context<'_>| -> Poll<()> { todo!("yield with {:?}", cx.waker() as &Waker) })
}
