---
title: "join!, select! and timeouts"
summary: "Waiting for several things at once, keeping the first one to finish, setting time limits and cancelling."
zone: 10
order: 7
xp: 80
exercises: [select-quiz, select-fill, race-futures]
---

With `tokio::spawn` you launch independent tasks. But often, inside a single task, you want to combine waits: make two requests at once, keep whichever answers first or give up if something takes too long. tokio comes with macros for each case.

## `join!`: all at once

`tokio::join!` waits for several futures **at once** inside the same task, like the `join2` you wrote, and returns a tuple with all the results:

```rust
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn scout(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{name} is back")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b, c) = tokio::join!(scout("Ana", 30), scout("Leo", 20), scout("Mia", 10));
    println!("{a}, {b}, {c}");
    println!("in about 30 ms, not 60: {} ms", start.elapsed().as_millis());
}
```

If the futures return `Result`, `tokio::try_join!` does the same but stops at the first `Err`, like the `?` operator.

## `select!`: the first one to finish

`tokio::select!` waits for several futures and keeps **the first** one that finishes. Each branch has the form `pattern = future => code`:

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn courier(name: &str, ms: u64) -> &str {
    sleep(Duration::from_millis(ms)).await;
    name
}

#[tokio::main]
async fn main() {
    let winner = tokio::select! {
        first = courier("dove", 40) => format!("the {first} arrived first"),
        first = courier("hawk", 10) => format!("the {first} arrived first"),
    };
    println!("{winner}"); // the hawk arrived first
}
```

And what about the dove? Its future is **dropped** as soon as the hawk wins. It never finishes its trip.

## Cancelling is dropping

This is a key idea of async in Rust: **cancelling a future is simply to stop polling it and drop it**. Since a future only moves forward when someone polls it, if nobody does, it stays stopped at its last `.await` forever, and dropping it frees its data. The code that came after that `.await` **never runs**.

It is very convenient, but it makes you think: if a future is cancelled halfway (for example, between "take money out of one account" and "put it in the other"), the work is left half done. That is why a future is called *cancel-safe* when cancelling it at any `.await` leaves nothing broken.

## `timeout`: with a time limit

`tokio::time::timeout` wraps a future and gives it a deadline. It returns `Ok(result)` if it finishes in time, or `Err` if the deadline passes; in that case, the future is cancelled:

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn slow_bridge() -> &'static str {
    sleep(Duration::from_millis(200)).await;
    "the bridge comes down"
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(20), slow_bridge()).await {
        Ok(message) => println!("{message}"),
        Err(_) => println!("too slow: we take the river"),
    }
}
```

It is the same idea as a `select!` between the future and a `sleep`, already packaged.

## `select!` in a loop

A very common pattern: a loop that handles whatever arrives first, with a clock setting the pace. `tokio::time::interval` gives a tick every so often:

```rust
use std::time::Duration;
use tokio::time::{interval, sleep};

#[tokio::main]
async fn main() {
    let mut clock = interval(Duration::from_millis(10));
    let alarm = sleep(Duration::from_millis(45));
    tokio::pin!(alarm); // so it can be awaited several times from the loop

    let mut ticks = 0;
    loop {
        tokio::select! {
            _ = clock.tick() => ticks += 1,
            _ = &mut alarm => break,
        }
    }
    println!("clock ticks before the alarm: {ticks}");
}
```

`alarm` is created once, before the loop, and on each turn it is awaited by reference (`&mut alarm`). For that it must be pinned with `tokio::pin!`, the same `pin!` you already know. If you wrote `sleep(...)` inside the `select!`, a new timer would be created on every turn and the alarm would never go off.

## Mission

A question, a `select!` to complete and your own versions of `race` and a turn limit, written by hand with `poll`.
