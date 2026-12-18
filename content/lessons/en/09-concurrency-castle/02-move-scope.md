---
title: "move and thread::scope"
summary: "Why a thread cannot simply borrow, how to hand it its data with move and how to lend with scope."
zone: 9
order: 2
xp: 70
exercises: [scope-quiz, scope-fill, scope-words]
---

In the previous lesson a `move` showed up in front of the thread's closure. It is not decoration: without it, the code often does not compile. Let's see why, and how `thread::scope` lets you lend data to threads without giving it away.

## A thread cannot simply borrow

```rust compile_fail=E0373
use std::thread;

fn main() {
    let soldiers = vec!["Ana", "Leo", "Mia"];
    let handle = thread::spawn(|| {
        println!("roll call: {soldiers:?}");
    });
    handle.join().unwrap();
}
```

The closure only **reads** `soldiers`, so it tries to borrow it. But the compiler refuses: `closure may outlive the current function, but it borrows soldiers`. As far as `spawn` knows, a thread can live **longer than the function that launched it**: nothing forces you to `join`, and `main` could end and free `soldiers` while the thread is still reading it. That reference would be left dangling, and Rust does not allow it.

That is why `thread::spawn` requires the closure to be `'static`: it must not borrow anything that could disappear before it does.

## `move`: the thread takes its data along

The most common fix is `move`: the closure takes **ownership** of what it uses. There is no borrow anymore, so nothing can be left dangling:

```rust
use std::thread;

fn main() {
    let soldiers = vec!["Ana", "Leo", "Mia"];
    let handle = thread::spawn(move || {
        println!("roll call: {soldiers:?}");
        soldiers.len()
    });
    println!("{} soldiers on the wall", handle.join().unwrap());
}
```

The price is that `soldiers` now belongs to the thread: after the `spawn`, `main` cannot use it. If `main` needs it too, you clone it first and each one keeps its own. And if the thread returns something, like the length here, `join` hands it to `main`.

## `thread::scope`: lending with a guarantee

Sometimes what you want is exactly to lend: have several threads read (or change) the function's data and, once they are done, keep using it. That is what `thread::scope` is for:

```rust
use std::thread;

fn main() {
    let walls = vec![12, 7, 30, 5];
    let mut repairs = 0;

    thread::scope(|s| {
        s.spawn(|| {
            let total: u32 = walls.iter().sum();
            println!("stones in total: {total}");
        });
        s.spawn(|| {
            println!("tallest wall: {:?}", walls.iter().max());
        });
        s.spawn(|| {
            repairs = walls.iter().filter(|h| **h < 10).count();
        });
    });

    // Here every thread in the scope has already finished.
    println!("{walls:?}, walls to repair: {repairs}");
}
```

`thread::scope` takes a closure with an `s` (the *scope*), and threads are launched with `s.spawn`. The key: **`scope` does not end until all its threads have ended**. It does the `join` by itself. Since the compiler knows no thread outlives the scope, it lets them borrow what is outside, with no `move` and no `'static`.

The borrowing rules still apply: two threads read `walls` at the same time (many reads, fine), and one writes to `repairs` (a single write, fine). If two threads tried to change `repairs`, it would not compile.

## Splitting the work into pieces

A very typical use: dividing a slice into pieces that do not overlap, and having each thread **modify** its own. `chunks_mut` gives separate `&mut` pieces, so there is no conflict:

```rust
use std::thread;

fn main() {
    let mut torches = vec![1, 2, 3, 4, 5, 6, 7];

    thread::scope(|s| {
        for part in torches.chunks_mut(3) {
            s.spawn(move || {
                for torch in part {
                    *torch *= 10;
                }
            });
        }
    });

    println!("{torches:?}"); // [10, 20, 30, 40, 50, 60, 70]
}
```

Here `move` moves **the borrow** `part` (a `&mut [i32]`) into the thread, not the whole vector. Each thread takes its piece, and when the scope ends `torches` is available again, with everything changed.

Scoped threads can return values too: `s.spawn` returns a handle with its `join()`, just like `thread::spawn`.

## Which one to use?

- `thread::scope` when the work starts and ends inside one function and you want to use its data without copying it.
- `thread::spawn` with `move` when the thread must stay alive on its own (a server, a lookout that never stops) and needs to own its things.

## Mission

A question, a gap with `scope` and a scribe who counts and copies scrolls with several threads at once.
