---
title: "Send and Sync"
summary: "The two traits that decide what can cross between threads, and why the compiler protects you."
zone: 9
order: 6
xp: 70
exercises: [send-quiz, sync-quiz, send-port]
---

You have already seen the compiler reject an `Rc` inside `thread::spawn`. How does it know? There is no special rule for `Rc` in the compiler: it all comes from two very small traits, **`Send`** and **`Sync`**. Understanding them is understanding why Rust's concurrency is called *fearless*: the typical thread bugs never get to compile.

## `Send`: it can be moved to another thread

A type is `Send` if it is safe to **hand its ownership** to another thread. Almost everything is: numbers, `String`, `Vec<T>` (if `T` is `Send`), `Box<T>`, `Arc<T>`, `Mutex<T>`...

`Rc<T>` is **not** `Send`: if a thread took a clone, both could touch the owner count at the same time. That is why `thread::spawn` requires the closure and everything it captures to be `Send`, and that is why your `Rc` did not get through.

`mpsc::Sender::send` requires it too: only what is `Send` can be sent through a channel.

## `Sync`: it can be shared between threads

A type is `Sync` if it is safe for **several threads to use it at once through references** `&T`. In other words: `T` is `Sync` if `&T` is `Send`.

- Numbers, `String`, `Vec`... are `Sync`: with a `&` you can only read, and reading at the same time does no harm.
- `RefCell<T>` is **not** `Sync`: with a `&RefCell` you can write (`borrow_mut`), and its borrow count is not ready for threads. Neither is `Cell<T>`.
- `Mutex<T>` **is** `Sync` (if `T` is `Send`): with a `&Mutex` you can also write, but the lock guarantees it happens in turns.

That is why, even though `thread::scope` lets you borrow, it does not let you share a `RefCell`:

```rust compile_fail=E0277
use std::cell::RefCell;
use std::thread;

fn main() {
    let log = RefCell::new(Vec::new());
    thread::scope(|s| {
        s.spawn(|| log.borrow_mut().push("north"));
        s.spawn(|| log.borrow_mut().push("south"));
    });
    println!("{:?}", log.borrow());
}
```

The error says that `RefCell<Vec<&str>>` `cannot be shared between threads safely`. The fix is to swap the piece that is not meant for threads for the one that is:

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let log = Mutex::new(Vec::new());
    thread::scope(|s| {
        s.spawn(|| log.lock().unwrap().push("north"));
        s.spawn(|| log.lock().unwrap().push("south"));
    });
    let mut entries = log.into_inner().unwrap();
    entries.sort();
    println!("{entries:?}"); // ["north", "south"]
}
```

## The table of equivalents

For almost every single-thread tool there is a sibling for several threads:

| Single thread | Several threads |
| --- | --- |
| `Rc<T>` | `Arc<T>` |
| `RefCell<T>` | `Mutex<T>` (or `RwLock<T>`, next lesson) |
| `Cell<u32>` | `AtomicU32` (next lesson) |
| `Rc<RefCell<T>>` | `Arc<Mutex<T>>` |

The ones on the left are lighter. Use them while there are no threads; if one day there are, the compiler will tell you what needs to change.

## Automatic traits

There is no need to write `impl Send for ...`: `Send` and `Sync` are **auto traits**. The compiler gives them to your structs and enums by itself if **all their fields** have them. A struct with an `Rc` field stops being `Send`; one with an `Arc<Mutex<...>>` is `Send`. That is why the `Scoreboard` from the previous lesson could be moved into threads without saying anything.

You can check whether a type is `Send` or `Sync` with a generic function that does nothing, but whose bound the compiler checks:

```rust
use std::sync::{Arc, Mutex};

fn must_be_send<T: Send>() {}
fn must_be_sync<T: Sync>() {}

#[allow(dead_code)]
struct Garrison {
    soldiers: Arc<Mutex<Vec<String>>>,
    gate_open: bool,
}

fn main() {
    must_be_send::<Garrison>();
    must_be_sync::<Garrison>();
    must_be_send::<Vec<String>>();
    println!("it all compiles: Garrison is Send and Sync");
}
```

Writing `impl Send` by hand is only possible with `unsafe`, and it is a promise the compiler cannot check. You will see it in the Unsafe Dungeon; in normal code, it is never needed.

## Mission

Two questions and a guard log that has to be made ready for threads.
