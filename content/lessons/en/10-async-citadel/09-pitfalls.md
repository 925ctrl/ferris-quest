---
title: "Async pitfalls"
summary: "The most common mistakes: forgetting .await, blocking the executor and holding locks or Rc across an .await."
zone: 10
order: 9
xp: 80
exercises: [pitfall-quiz, pitfall-send-quiz, yield-chunks]
---

Async has a few traps almost everyone falls into at first. You already know the pieces that explain them (lazy futures, `poll` in turns, tasks that travel between threads), so now they are easy to understand.

## Pitfall 1: forgetting the `.await`

A future does nothing until it is awaited. If you forget the `.await`, you do not get the result, but the future without running it:

```rust compile_fail=E0308
async fn count_guards() -> u32 {
    12
}

async fn report() {
    let guards: u32 = count_guards(); // missing .await
    println!("{guards} guards");
}

fn main() {
    let _ = report();
}
```

Here the compiler saves you because you expected a `u32` and got a future (error `E0308`, mismatched types). But if you do not use the result, for example a bare `save_report();`, it only gives you a *warning*: "futures do nothing unless you `.await` or poll them". **Never ignore that warning**: it means that code is not running.

## Pitfall 2: blocking the executor

An executor can only switch tasks when the current one returns `Pending`, that is, at an `.await` that has to wait. A task doing a long computation without any `.await` (or calling `thread::sleep`, or reading a file with `std::fs`) **does not let go of the thread**, and the other tasks on that thread are stuck. See it with the mini executor from lesson 4:

```rust
use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::poll_fn;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut queue: VecDeque<Pin<Box<dyn Future<Output = ()>>>> = VecDeque::new();

    let greedy_log = Rc::clone(&log);
    queue.push_back(Box::pin(async move {
        for step in 1..=3 {
            greedy_log.borrow_mut().push(format!("greedy {step}")); // no .await
        }
    }));
    let polite_log = Rc::clone(&log);
    queue.push_back(Box::pin(async move {
        for step in 1..=3 {
            polite_log.borrow_mut().push(format!("polite {step}"));
            yield_now().await;
        }
    }));
    let watch_log = Rc::clone(&log);
    queue.push_back(Box::pin(async move {
        watch_log.borrow_mut().push(String::from("lookout: my turn at last!"));
    }));

    let mut cx = Context::from_waker(Waker::noop());
    while let Some(mut task) = queue.pop_front() {
        if task.as_mut().poll(&mut cx).is_pending() {
            queue.push_back(task);
        }
    }
    for line in log.borrow().iter() {
        println!("{line}");
    }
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
```

The greedy task does its three steps in one go and the lookout waits; the polite one gives up its turn at every step and lets the lookout through right away. With three steps you do not notice, but with a ten-second loop, **everything** else on that thread freezes for ten seconds: unanswered requests, timers that do not go off...

The fixes:

- To wait, `tokio::time::sleep(...).await`, never `thread::sleep`.
- For heavy work or blocking functions, `tokio::task::spawn_blocking`.
- For long loops that must stay async, give up the turn now and then with `tokio::task::yield_now().await`.

## Pitfall 3: a `std::sync::Mutex` guard across an `.await`

This does not compile:

```text
let mut guard = shared.lock().unwrap();             // std::sync::Mutex
tokio::time::sleep(Duration::from_millis(10)).await; // the guard is still alive here
*guard += 1;

error: future cannot be sent between threads safely
```

Why? Everything still alive across an `.await` is stored inside the future, and a `tokio::spawn` task can change threads at every `.await`. A `std` `MutexGuard` is not `Send`: it must be released on the same thread that took it. Besides, even if it compiled, holding a lock while you wait would block the other tasks that want it.

The usual fix is to **drop the guard before the `.await`**, wrapping it in a block:

```rust
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let counter = Arc::new(Mutex::new(0));
    let shared = Arc::clone(&counter);
    let task = tokio::spawn(async move {
        {
            let mut guard = shared.lock().unwrap();
            *guard += 1;
        } // the guard is dropped here, before waiting
        tokio::time::sleep(Duration::from_millis(10)).await;
        *shared.lock().unwrap() += 1;
    });
    task.await.unwrap();
    println!("counter: {}", counter.lock().unwrap()); // 2
}
```

If you really need the lock during the wait, use `tokio::sync::Mutex`, as you saw in the previous lesson.

## Pitfall 4: `Rc` and `RefCell` across an `.await`

It is the same error for the same reason: an `Rc` is not `Send`, so it cannot live across an `.await` inside a `tokio::spawn` task.

```text
let banner = Rc::new(String::from("hello"));
tokio::task::yield_now().await; // banner is still alive here
println!("{banner}");

error: future cannot be sent between threads safely
```

Fixes: use `Arc` instead of `Rc` (and `Mutex` instead of `RefCell`), or make the `Rc` end before the `.await`. Only what **crosses** an `.await` matters: an `Rc` created and dropped between two `.await`s is no trouble.

```rust
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let task = tokio::spawn(async {
        let banner = Arc::new(String::from("hello"));
        tokio::task::yield_now().await;
        banner.len()
    });
    println!("{}", task.await.unwrap()); // 5
}
```

## Mission

Two questions about pitfalls and a long task that learns to give up its turn.
