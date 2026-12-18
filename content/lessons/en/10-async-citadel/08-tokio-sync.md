---
title: "Async channels and locks"
summary: "tokio::sync: mpsc and oneshot channels, a Mutex you can await and spawn_blocking for heavy work."
zone: 10
order: 8
xp: 80
exercises: [tchan-quiz, tchan-fill, tchan-order]
---

In the castle you used channels and `Mutex` from the standard library to coordinate threads. tokio tasks need versions that **wait with `.await`** instead of blocking the thread. You will find them in `tokio::sync`.

## `mpsc`: the async channel

`tokio::sync::mpsc::channel(n)` creates a channel like the `std` one, but with a **capacity** `n`: if the buffer is full, `send` waits (with `.await`) until there is room. That slows down a sender that is too fast, something called *backpressure*.

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(8);

    for tower in 1..=3 {
        let tx = tx.clone();
        tokio::spawn(async move {
            for signal in 1..=2 {
                tx.send(format!("tower {tower}, signal {signal}")).await.unwrap();
            }
        });
    }
    drop(tx); // otherwise the receiver would wait forever

    let mut count = 0;
    while let Some(message) = rx.recv().await {
        println!("{message}");
        count += 1;
    }
    println!("{count} signals received"); // 6
}
```

It is just like with threads: the sender is cloned for each task, `recv().await` gives `None` when no sender is left, and that is why we drop the original with `drop(tx)`. The order of the signals between towers can change on every run.

## `oneshot`: a single answer

`oneshot::channel()` is a channel for **a single value**. It is used to ask another task for something and wait for its answer. Its sender is not cloned, and `send` needs no `.await`:

```rust
use tokio::sync::{mpsc, oneshot};

// A request carries inside the channel to answer through.
struct Question {
    word: String,
    reply: oneshot::Sender<usize>,
}

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<Question>(4);

    // The tower sage answers questions while they keep coming.
    tokio::spawn(async move {
        while let Some(question) = rx.recv().await {
            let _ = question.reply.send(question.word.chars().count());
        }
    });

    for word in ["dragon", "citadel"] {
        let (reply, answer) = oneshot::channel();
        tx.send(Question { word: word.to_string(), reply }).await.unwrap();
        println!("{word}: {} letters", answer.await.unwrap());
    }
}
```

This pattern (one task that owns some data, serves requests through a channel and answers through `oneshot`) is very common: it avoids sharing data with a `Mutex`, because only one task touches it.

## tokio's `Mutex`

Can you use `std::sync::Mutex` inside a task? Yes, **as long as you do not keep the guard across an `.await`**. If you need to hold the lock while waiting for something, use `tokio::sync::Mutex`: its `lock()` is a future, and while it waits for its turn it does not block the thread.

```rust
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let ledger = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();

    for scribe in ["Ana", "Leo"] {
        let ledger = Arc::clone(&ledger);
        handles.push(tokio::spawn(async move {
            let mut pages = ledger.lock().await; // waits its turn without blocking
            pages.push(format!("{scribe} starts"));
            tokio::time::sleep(Duration::from_millis(10)).await; // with the lock held
            pages.push(format!("{scribe} finishes"));
        }));
    }
    for handle in handles {
        handle.await.unwrap();
    }

    println!("{:?}", ledger.lock().await);
}
```

Each scribe writes their two lines together: nobody sneaks in between, even with a `sleep` in the middle. The rule of thumb: use the `std` `Mutex` for short sections without `.await` (it is faster), and tokio's when the lock has to cross an `.await`.

## `spawn_blocking`: heavy work, on the side

Async tasks should reach their next `.await` quickly. A long computation or a blocking function (reading a big file with `std::fs`, compressing data...) hogs the thread and slows down all the others. That is what `tokio::task::spawn_blocking` is for: it runs a normal closure on a **separate thread pool**, made for blocking, and gives you a `JoinHandle` you can await:

```rust
fn count_primes(limit: u64) -> usize {
    (2..limit).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).count()
}

#[tokio::main]
async fn main() {
    let heavy = tokio::task::spawn_blocking(|| count_primes(50_000));
    // meanwhile, async tasks keep going at their own pace
    let primes = heavy.await.unwrap();
    println!("primes below 50,000: {primes}"); // 5133
}
```

## Mission

A question, a channel to complete and an order with a `oneshot` answer to put in order.
