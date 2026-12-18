---
title: "Threads"
summary: "Doing several things at once with thread::spawn, waiting with join and collecting results."
zone: 9
order: 1
xp: 60
exercises: [thread-quiz, thread-fill, thread-sum]
---

Welcome to the Concurrency Castle. Until now your programs did one thing after another, on a single line of execution. But your computer has several cores and can work on several things **at once**. Each of those lines of execution is called a **thread**.

## `thread::spawn`

`std::thread::spawn` takes a closure and runs it on a new thread, in parallel with the one that launched it:

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let guard = thread::spawn(|| {
        for i in 1..=3 {
            println!("guard: round {i}");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..=3 {
        println!("king: audience {i}");
        thread::sleep(Duration::from_millis(1));
    }

    guard.join().unwrap();
}
```

If you run it several times, the guard's and the king's lines come out **mixed, and not always in the same order**. It is the first thing to accept about threads: the operating system decides when each one works, and you do not control that schedule.

`thread::sleep` puts the current thread to sleep for a while. Here it only makes the mixing noticeable.

## `join`: waiting for it to finish

`spawn` returns a `JoinHandle`. Its `join()` method **waits** for the thread to finish. This matters: when `main` ends, the whole program ends, and threads still working are cut off halfway. Without the `join` at the end, the guard might not finish its rounds.

`join()` returns a `Result`: `Err` if the thread ended with a panic. A panic in a thread does not bring down the whole program; only that thread, and whoever calls `join` finds out.

## Threads that return a value

The closure can return a value, and `join()` gives it to you inside the `Ok`:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        let mut total: u64 = 0;
        for n in 1..=1_000 {
            total += n;
        }
        total
    });

    // Meanwhile, main can do other things...
    println!("main keeps working");

    let total = handle.join().unwrap();
    println!("the thread computed {total}"); // 500500
}
```

## Many threads

The usual thing is to launch several, keep their handles in a `Vec` and wait for all of them afterwards:

```rust
use std::thread;

fn main() {
    let mut handles = Vec::new();
    for tower in 1..=4 {
        handles.push(thread::spawn(move || tower * 100));
    }

    let results: Vec<u32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{results:?}"); // [100, 200, 300, 400]
}
```

Even though the threads finish in any order, the results come out in order: we collect them in the order we stored the handles.

And that `move` in front of the closure? The thread keeps its own copy of `tower`. We look at it in depth in the next lesson.

## When is it worth it?

Launching a thread costs some time and memory. It is worth it for long jobs that can be split up (processing many files, big computations) or for waiting on slow things without blocking everything else. To add up ten numbers, a thread is slower than doing it directly.

## Mission

A question, a gap to fill and a sum split across several threads.
