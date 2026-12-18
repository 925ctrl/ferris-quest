---
title: "Arc<T> and Arc<Mutex<T>>"
summary: "Several owners across threads with Arc, and the classic Arc<Mutex<T>> pattern."
zone: 9
order: 5
xp: 70
exercises: [arc-quiz, arc-fill, arc-bank]
---

With `thread::scope` threads can borrow a `Mutex`. But `thread::spawn` threads borrow nothing: they need to **own** what they use. How can several threads own the same mutex? At the Functional River you saw the answer for a single thread: `Rc`. For several threads, its big brother: **`Arc`**.

## `Rc` does not work across threads

```rust compile_fail=E0277
use std::rc::Rc;
use std::thread;

fn main() {
    let banner = Rc::new(String::from("golden lion"));
    let copy = Rc::clone(&banner);
    let handle = thread::spawn(move || {
        println!("the banner: {copy}");
    });
    handle.join().unwrap();
}
```

The error says that `Rc<String>` `cannot be sent between threads safely`. The reason: `Rc` keeps its owner count in a normal number. If two threads cloned or dropped their `Rc` at the same time, both could read the count, change it and write it back over each other, and the count would end up wrong: the memory would be freed too early or never. The compiler prevents it.

## `Arc`: the atomic `Rc`

`Arc<T>` (*atomically reference counted*) is the same as `Rc<T>`, but its count uses **atomic** operations, which the processor guarantees even when several threads do them at once. It costs a bit more, which is why both exist: `Rc` for one thread, `Arc` for several.

```rust
use std::sync::Arc;
use std::thread;

fn main() {
    let banner = Arc::new(String::from("golden lion"));
    let mut handles = Vec::new();

    for tower in 1..=3 {
        let banner = Arc::clone(&banner);
        handles.push(thread::spawn(move || {
            format!("tower {tower} raises the {banner}")
        }));
    }

    for handle in handles {
        println!("{}", handle.join().unwrap());
    }
    println!("owners at the end: {}", Arc::strong_count(&banner)); // 1
}
```

The pattern is always the same: **before** each `spawn`, an `Arc::clone` (which only copies the pointer and adds 1 to the count), and that clone is moved into the thread. When the thread ends, its clone is dropped and the count goes down.

## `Arc<Mutex<T>>`: shared and modifiable

`Arc` only gives **read** access, like `Rc`. To change the shared data you need something inside that keeps order: a `Mutex`. Together they form the most famous pattern of concurrency in Rust, a cousin of `Rc<RefCell<T>>`:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let treasury = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();

    for village in ["Oakvale", "Pinewood", "Ford"] {
        let treasury = Arc::clone(&treasury);
        handles.push(thread::spawn(move || {
            treasury.lock().unwrap().push(format!("tribute from {village}"));
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let mut tributes = treasury.lock().unwrap().clone();
    tributes.sort();
    println!("{tributes:?}");
}
```

Each piece has its role:

| Piece | What for |
| --- | --- |
| `Arc` | Several threads own the same data. |
| `Mutex` | Only one at a time changes it. |
| `Arc::clone` | One more owner, before each `spawn`. |
| `lock()` | Asking for your turn to use it. |

## A struct that shares itself

It is very handy to hide the `Arc<Mutex<...>>` inside a struct that derives `Clone`. Cloning the struct clones the `Arc`, so all the clones see **the same** data:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
struct Scoreboard {
    points: Arc<Mutex<u32>>,
}

impl Scoreboard {
    fn add(&self, n: u32) {
        *self.points.lock().unwrap() += n;
    }

    fn total(&self) -> u32 {
        *self.points.lock().unwrap()
    }
}

fn main() {
    let board = Scoreboard { points: Arc::new(Mutex::new(0)) };
    let handles: Vec<_> = (1..=4)
        .map(|knight| {
            let board = board.clone();
            thread::spawn(move || board.add(knight * 10))
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("points: {}", board.total()); // 100
}
```

Whoever uses `Scoreboard` sees neither the `Arc` nor the `Mutex`: they clone the scoreboard and call its methods from any thread.

## Mission

A question, a gap with `Arc` and the castle bank paying its guards from several threads.
