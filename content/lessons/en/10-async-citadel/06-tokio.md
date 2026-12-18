---
title: "tokio"
summary: "Rust's most used executor: #[tokio::main], tokio::spawn, JoinHandle and tokio::time::sleep."
zone: 10
order: 6
xp: 80
exercises: [tokio-quiz, tokio-fill, tokio-order]
---

You now know how an executor works inside. Time to use a real one: **tokio**, the executor used by most servers and network tools written in Rust. It comes with everything ours lacks: a pool of threads sharing the tasks, timers, networking, files, channels and much more.

## Adding it to the project

tokio is a crate, so it goes in `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

The `full` feature turns on all its parts. In big projects you pick only the ones you need (`rt-multi-thread`, `macros`, `time`, `net`...), to compile less.

## `#[tokio::main]`

With tokio, `main` can be `async`. The `#[tokio::main]` attribute creates the runtime and runs your `main` inside it, just like our `block_on` did:

```rust
use std::time::Duration;

#[tokio::main]
async fn main() {
    println!("the lookout starts the watch");
    tokio::time::sleep(Duration::from_millis(50)).await;
    println!("50 ms later: all quiet");
}
```

Look at `tokio::time::sleep`: it is the async version of `thread::sleep`. It does not put the thread to sleep; it creates a future the runtime wakes on time, like the `Timer` you wrote. Meanwhile, the thread is free for other tasks.

## `tokio::spawn`: tasks

`tokio::spawn` launches a future as an independent **task**, which the runtime runs on its own. It is the `thread::spawn` of the async world, but far lighter: launching a hundred thousand tasks is normal.

```rust
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let mut handles = Vec::new();

    for tower in 1..=100u64 {
        handles.push(tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(30)).await;
            tower * 2
        }));
    }

    let mut total = 0;
    for handle in handles {
        total += handle.await.unwrap();
    }

    println!("total: {total}"); // 10100
    println!("100 waits of 30 ms? {} ms in total", start.elapsed().as_millis());
}
```

A hundred tasks that wait 30 ms each finish in a little over 30 ms, not three seconds: they all wait **at the same time**.

`tokio::spawn` returns a `JoinHandle`. When you `.await` it, you wait for the task to finish and get a `Result`: `Ok(value)`, or `Err` if the task panicked (just like `join` with threads).

## Tasks travel between threads

tokio's normal runtime has **several threads** (one per core) and moves tasks from one to another to make use of them all. That is why `tokio::spawn` asks for the same things as `thread::spawn`:

- `'static`: the task cannot borrow anything from whoever launches it. You use `async move` and clone the data (or share it with `Arc`).
- `Send`: everything the task keeps **between two `.await`s** must be able to change threads. An `Rc` or a `RefCell` alive across an `.await` makes it not compile.

```rust
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let treasury = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for village in 1..=10 {
        let treasury = Arc::clone(&treasury);
        handles.push(tokio::spawn(async move {
            *treasury.lock().unwrap() += village;
        }));
    }
    for handle in handles {
        handle.await.unwrap();
    }

    println!("treasury: {}", treasury.lock().unwrap()); // 55
}
```

They are the same tools from the castle: `Arc` to share, `Mutex` to change in turns.

## Tests with tokio

To test async code, tokio comes with `#[tokio::test]`, which does to each test what `#[tokio::main]` does to `main`:

```rust
async fn double(n: u32) -> u32 {
    n * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn doubles() {
        assert_eq!(double(21).await, 42);
    }
}

fn main() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    println!("{}", runtime.block_on(double(21)));
}
```

That `main` shows what lies under `#[tokio::main]`: creating a `Runtime` and calling its `block_on`.

## Mission

A question, a tokio program to complete and another to put in order.
