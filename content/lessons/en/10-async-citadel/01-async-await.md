---
title: "async and .await"
summary: "Why asynchronous programming exists, what an async fn returns and who runs the futures."
zone: 10
order: 1
xp: 70
exercises: [async-quiz, async-fill, async-recipes]
---

Welcome to the Async Citadel. In the castle you learned to do several things at once with threads. But many programs spend almost all their time **waiting**: for an answer to arrive over the network, for a file to be read, for a second to pass. A web server with ten thousand connected clients does not need ten thousand cores working: it needs to **wait** for ten thousand things at once without spending ten thousand threads. That is what **asynchronous** (*async*) programming is for.

## The idea: tasks that give up their turn

With threads, the operating system splits the time: it takes the processor away from one thread and gives it to another whenever it wants. With async, tasks are more polite: they work until they have to wait for something and then **give up their turn** themselves. A single thread can hop between thousands of tasks, moving forward whichever one is ready. Each task costs very little memory, much less than a thread.

In Rust, a task that can wait is represented by a **future**: a value that will have a result *some day*.

## `async fn` returns a future

Putting `async` in front of `fn` changes what it returns: instead of the result, it returns a future that **will produce** that result. And inside an `async fn`, `.await` waits for another future and gives you its value:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn heat_oven() -> u32 {
    180
}

async fn bake(bread: &str) -> String {
    let degrees = heat_oven().await;
    format!("{bread} baked at {degrees} degrees")
}

fn main() {
    let future = bake("rye bread");
    println!("{}", block_on(future));
}

// A minimal executor. In lesson 3 you will understand it line by line.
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

What is new:

- `bake("rye bread")` **does not bake anything yet**: it only creates the future, with everything needed to do it later.
- `.await` goes **after**: `heat_oven().await`. It can only be used inside an `async fn` (or an `async` block, which you will see later).
- `Future` is the trait of all futures. Its result type is called `F::Output`.

## Futures are lazy

This is the most important thing, and the most surprising: a future **does nothing until someone runs it**. Look at the order of the messages:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn sound_horn() -> &'static str {
    println!("2. the horn sounds!");
    "the gate opens"
}

fn main() {
    let horn = sound_horn();
    println!("1. the future exists, but the horn has not sounded yet");
    let result = block_on(horn);
    println!("3. {result}");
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

Number 1 is printed first, even though `sound_horn()` was called before. The body of the function only runs when `block_on` runs the future. If you create a future and never run it or `.await` it, its code **never** runs; the compiler warns you with `unused implementer of Future that must be used`.

## Who runs the futures?

`main` cannot be `async` on its own: someone has to run the first future. That someone is an **executor** (or *runtime*). Rust's standard library defines the `Future` trait, but **ships no executor**: you pick one for each program. The most used is **tokio**, which you will see from lesson 6.

In the meantime we will use that ten-line `block_on`: it runs a future until it finishes. It is very simple (and not efficient at all: it keeps asking whether the future is done), but enough to understand the language without depending on any crate.

## `.await` chains, it does not parallelize

Inside an `async fn`, each `.await` waits for the previous thing to finish before moving on:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn gather(resource: &str, amount: u32) -> u32 {
    println!("gathering {amount} of {resource}");
    amount
}

async fn build_wall() -> u32 {
    let stone = gather("stone", 30).await;
    let wood = gather("wood", 12).await;
    stone + wood
}

fn main() {
    println!("materials: {}", block_on(build_wall())); // 42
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

First the stone, then the wood. To do several waits **at the same time** there are special tools (like `join`), which you will see in the next lessons. Async code reads like normal code, top to bottom, and that is a big part of its charm.

## Mission

A question, some gaps with `async` and `.await` and the citadel's recipe book written with async functions.
