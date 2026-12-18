use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// Runs a future to the end.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

#[derive(Debug)]
pub struct Toll {
    gates: u32,
    polls: u32,
}

pub fn toll(gates: u32) -> Toll {
    // Your code here
    todo!("a toll with {gates} gates")
}

impl Future for Toll {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        // Your code here
        todo!("poll {self:?} with {cx:?}")
    }
}

/// Goes through one toll per number in `gates`; adds up their results.
pub async fn journey(gates: &[u32]) -> u32 {
    // Your code here
    todo!("travel through {gates:?}")
}
