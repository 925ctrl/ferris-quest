---
title: "The Future trait"
summary: "What lies under async: poll, Poll::Ready, Poll::Pending and writing a future by hand."
zone: 10
order: 2
xp: 80
exercises: [future-quiz, future-fill, future-tolls]
---

`async` and `.await` are handy, but they hide what really happens. In this lesson we lift the lid: you will see the `Future` trait, write a future by hand and understand exactly what "waiting" means in Rust.

## The trait

Every future implements this standard library trait (simplified):

```text
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

- `Output` is the type of the final result.
- `poll` is the only function. The executor calls it to **move the future forward**, and the answer is a `Poll`:

```text
pub enum Poll<T> {
    Ready(T),   // done: here is the result
    Pending,    // not yet: ask me again later
}
```

Running a future means calling `poll` until it gives `Ready`. That is all the `block_on` from the previous lesson does.

Do not worry about `Pin<&mut Self>` yet: for almost every struct it works like a normal `&mut self`. The next lesson explains why it exists.

## A hand-made future

This future needs to be asked several times before it finishes, like a countdown:

```rust
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Countdown {
    remaining: u32,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.remaining == 0 {
            return Poll::Ready("the gates open!");
        }
        println!("{} to go...", self.remaining);
        self.remaining -= 1;
        cx.waker().wake_by_ref(); // "ask me again"
        Poll::Pending
    }
}

fn main() {
    println!("{}", block_on(Countdown { remaining: 3 }));
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

It prints `3 to go...`, `2 to go...`, `1 to go...` and, on the fourth call to `poll`, the final message.

## The `Context` and the waker

What is that `cx.waker().wake_by_ref()`? A real executor does **not** keep asking (that would burn the whole processor on nothing). When a future gives `Pending`, the executor sets it aside and does not look at it again until someone **wakes** it.

The `Context` carries a **waker**: an object that, when you call `wake()`, tells the executor "this future can move forward now, `poll` it again". That gives the most important rule of the trait:

> If `poll` returns `Pending`, the future must make sure someone calls the waker when it can move forward. If nobody calls it, the future sleeps forever.

In `Countdown`, the future wakes itself right away because on the next turn it can already move forward. A future waiting for a network message would keep a copy of the waker (`cx.waker().clone()`) and call it when the message arrives. Our `block_on` uses `Waker::noop()`, a waker that does nothing, because it keeps asking anyway. In the next lesson you will make one that really sleeps.

## What `async` does for you

When you write an `async fn`, the compiler turns it into a struct that implements `Future`: a **state machine** with one state per `.await`. Every time its `poll` is called, it moves forward to the next `.await`; if the future it is waiting for gives `Pending`, it returns `Pending` too, and next time it carries on from that very point.

That is why the local variables of an `async fn` survive between waits: they live inside that struct, not on the stack.

## Futures from the standard library

`std::future` comes with a few ready-made futures:

```rust
use std::future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn treasure() -> u32 {
    let gold = future::ready(40).await;
    let mut checks = 0;
    let silver = future::poll_fn(|cx| {
        checks += 1;
        if checks < 3 {
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(2)
        }
    })
    .await;
    gold + silver
}

fn main() {
    println!("treasure: {}", block_on(treasure())); // 42
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

- `future::ready(v)` is ready on the first try, with the value `v`.
- `future::poll_fn(closure)` creates a future whose `poll` is the closure: very handy for writing a small future without declaring a struct.
- `future::pending()` never finishes.

## Mission

A question, a `poll` to complete and the tolls on the road to the citadel.
