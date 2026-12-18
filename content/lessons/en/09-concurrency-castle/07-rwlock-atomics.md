---
title: "RwLock and atomics"
summary: "Many readers and one writer with RwLock, and lock-free counters with the atomic types."
zone: 9
order: 7
xp: 80
exercises: [atomic-quiz, atomic-fill, rwlock-config]
---

`Mutex` is the all-purpose tool, but not always the finest one. If almost every thread only **reads**, making them wait in line is a waste. And if the only shared thing is a number, a lock is too much. There are special tools for those two cases.

## `RwLock`: many read, one writes

`RwLock<T>` (*read-write lock*) follows the same rule as Rust's borrows, but checked at run time:

- `read()` gives read access. **Many** threads can read at once.
- `write()` gives write access, and only when **nobody** else is reading or writing.

```rust
use std::sync::RwLock;
use std::thread;

fn main() {
    let map = RwLock::new(vec!["gate", "tower", "moat"]);

    thread::scope(|s| {
        for scout in 1..=3 {
            let map = &map;
            s.spawn(move || {
                let places = map.read().unwrap();
                println!("scout {scout} knows {} places", places.len());
            });
        }
    });

    map.write().unwrap().push("dungeon");
    println!("{:?}", map.read().unwrap());
}
```

The three scouts read the map at the same time, without waiting for each other. The `write()` at the end waits until no reader is left.

When to use `RwLock` instead of `Mutex`? When reads are **many** and writes are **few**: a configuration, a cache, a price table. If writes are frequent, `Mutex` is simpler and usually just as fast.

## Atomic types: numbers without a lock

The types in `std::sync::atomic`, like `AtomicU32`, `AtomicUsize` or `AtomicBool`, are numbers that can be changed from several threads **without a lock**. The processor has special instructions to read, add and write in a single step nobody can interrupt:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let arrows = AtomicUsize::new(0);

    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..250 {
                    arrows.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });

    println!("arrows fired: {}", arrows.load(Ordering::Relaxed)); // 1000
}
```

Like `Mutex`, they change with just `&self`: they are another form of interior mutability. The most used methods:

| Method | What it does |
| --- | --- |
| `load(ord)` | Reads the value. |
| `store(v, ord)` | Writes a value. |
| `fetch_add(n, ord)` | Adds `n` and returns the **previous** value. |
| `fetch_sub(n, ord)` | Subtracts `n` and returns the previous value. |
| `swap(v, ord)` | Puts `v` and returns the previous one. |

## What about that `Ordering`?

Every atomic operation takes an `Ordering`, which tells the processor how much it must respect the order of **the other** memory operations around it. It is a deep topic, but to start with this is enough:

- `Ordering::Relaxed`: for counters and statistics, where only the final number matters. It is the fastest.
- `Ordering::SeqCst`: the strictest; all operations are seen in the same order from every thread. When in doubt, use this one.

When an atomic is used to **signal** that other data is ready (a "done" flag), the order really matters; there `SeqCst` is the safe choice.

## Global atomics

An atomic can live in a `static`, because it changes through `&self` and is `Sync`. That gives you a global counter with no `Arc` and no `Mutex`:

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

static NEXT_TICKET: AtomicU32 = AtomicU32::new(1);

fn take_ticket() -> u32 {
    NEXT_TICKET.fetch_add(1, Ordering::Relaxed)
}

fn main() {
    let mut tickets: Vec<u32> = thread::scope(|s| {
        let handles: Vec<_> = (0..5).map(|_| s.spawn(take_ticket)).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    tickets.sort();
    println!("{tickets:?}"); // [1, 2, 3, 4, 5]
}
```

Each thread gets a different number: `fetch_add` never gives the same value to two threads.

## Atomic or `Mutex`?

An atomic is for **a single number** (or bool). As soon as you need to change two things together (subtract from one account and add to another), two atomics are not enough: between one operation and the other, another thread could see the state halfway. For that, `Mutex`.

## Mission

A question, an atomic counter to complete and the castle configuration, read by many and written by few.
