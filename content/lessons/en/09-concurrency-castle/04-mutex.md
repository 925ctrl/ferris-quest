---
title: "Mutex<T>"
summary: "Shared data that several threads change in turns, with lock and MutexGuard."
zone: 9
order: 4
xp: 70
exercises: [mutex-quiz, mutex-fill, mutex-tally]
---

Channels are great for passing data from one thread to another. But sometimes several threads need to change **the same** piece of data: a tournament scoreboard, the castle inventory. The borrowing rules do not allow several `&mut` at once... unless someone keeps order. That someone is the **mutex**.

## A lock for your data

`Mutex` comes from *mutual exclusion*. A `Mutex<T>` keeps a value `T` and only lets **one thread at a time** use it. To use it you have to ask for the key with `lock()`:

```rust
use std::sync::Mutex;

fn main() {
    let gold = Mutex::new(100);

    {
        let mut coins = gold.lock().unwrap();
        *coins += 50;
    } // the lock is released here

    println!("{:?}", gold.lock().unwrap()); // 150
}
```

- `lock()` **waits** until the lock is free and then takes it. It returns a `Result` (we will see why shortly), hence the `unwrap()`.
- What it gives you is a `MutexGuard`: it works like a `&mut T` (with `*` you reach the value) and while it exists, nobody else can get in.
- The lock is released **on its own**, when the guard goes out of scope. You do not have to remember to open it: Rust does it for you with `Drop`, just like it frees memory.

Notice that `gold` is not `mut` and it still changes. It is interior mutability, as with `RefCell`, but ready for threads: instead of a panic when there are two borrows, the second thread **waits its turn**.

## Many threads, one counter

With `thread::scope`, the threads can borrow the mutex directly:

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let visitors = Mutex::new(0);

    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..1_000 {
                    *visitors.lock().unwrap() += 1;
                }
            });
        }
    });

    println!("visitors: {}", visitors.into_inner().unwrap()); // 8000
}
```

It always comes out as 8000. Without the mutex, two threads could read the same value at once, both add 1 and write the same result, losing a visit. Rust does not even let you write that broken version: without a mutex, it does not compile.

`into_inner()` takes the value out of the mutex once nobody else uses it (here, when the scope is over).

## Short locks

While a thread holds the guard, the others wait. That is why you want to hold it **as briefly as possible**:

```rust
use std::sync::Mutex;

fn slow_count(word: &str) -> usize {
    word.chars().filter(|c| "aeiou".contains(*c)).count()
}

fn main() {
    let scores = Mutex::new(Vec::new());
    let word = "fortress";

    // Bad: the slow computation would run with the lock held.
    // let mut list = scores.lock().unwrap();
    // list.push(slow_count(word));

    // Good: compute first, and lock only to store.
    let score = slow_count(word);
    scores.lock().unwrap().push(score);

    println!("{:?}", scores.lock().unwrap());
}
```

An expression like `scores.lock().unwrap().push(score)` takes the lock and releases it at the end of that same line. If you need to release a guard before its block ends, use `drop(guard)`.

## Poisoned mutex

And the `Result` from `lock()`? If a thread panics **while holding the lock**, the data may have been left half-changed. The mutex is marked as **poisoned** and the following `lock()` calls return `Err` as a warning. Usually an `unwrap()` is fine: if another thread failed halfway, the careful thing is to stop.

## A warning: the deadly embrace

If a thread asks for a lock that **it already holds**, it waits forever: nobody is going to release it. It is the simplest case of a **deadlock**, and Rust does not detect it at compile time. You will see it calmly in the deadlocks lesson; for now, the rule: do not call `lock()` twice in a row without releasing the first one.

## Mission

A question, a gap with the lock and the castle's vote count done by several threads.
