use std::pin::pin;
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

#[allow(async_fn_in_trait)]
pub trait Gate {
    async fn open(&self, visitor: &str) -> bool;
    fn name(&self) -> &str;
}

pub struct Password {
    pub name: String,
    pub word: String,
}

pub struct GuestList {
    pub name: String,
    pub names: Vec<String>,
}

impl Gate for Password {
    async fn open(&self, visitor: &str) -> bool {
        visitor == self.word
    }

    fn name(&self) -> &str {
        &self.name
    }
}

impl Gate for GuestList {
    async fn open(&self, visitor: &str) -> bool {
        self.names.iter().any(|n| n == visitor)
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// Tries `first` and then `second`.
pub async fn pass(first: &impl Gate, second: &impl Gate, visitor: &str) -> Result<(), String> {
    if !first.open(visitor).await {
        return Err(format!("stopped at {}", first.name()));
    }
    if !second.open(visitor).await {
        return Err(format!("stopped at {}", second.name()));
    }
    Ok(())
}

/// Calls `task(1)`, `task(2)`... until one gives `Ok`, at most `attempts` times.
pub async fn retry(attempts: u32, mut task: impl AsyncFnMut(u32) -> Result<u32, String>) -> Result<u32, String> {
    let mut last = Err(String::from("no attempts"));
    for n in 1..=attempts {
        last = task(n).await;
        if last.is_ok() {
            break;
        }
    }
    last
}
