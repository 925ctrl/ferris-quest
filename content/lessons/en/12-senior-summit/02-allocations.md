---
title: "Fewer allocations"
summary: "Asking for memory costs: with_capacity, reusing buffers, taking &str and Cow to copy only when needed."
zone: 12
order: 2
xp: 80
exercises: [alloc-quiz, cow-fill, cow-escape]
---

Every time you create a `String`, a `Vec` or a `Box`, the program asks the system *allocator* for memory, and when it is dropped, gives it back. It is fast, but not free: in a loop that runs millions of times, **allocations** are often the first thing that shows up in the profiler. This lesson is about asking for less memory without making the code harder.

## `with_capacity`: ask once

An empty `Vec` has no memory. As you fill it, every time it runs out of room it asks for a block **twice** as big and copies everything. If you know in advance how many elements it will have, ask for it all at once:

```rust
fn squares(n: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(i * i);
    }
    out
}

fn main() {
    let v = squares(1_000);
    println!("len {} · capacity {}", v.len(), v.capacity());
}
```

With `with_capacity(1_000)` there is **one** allocation instead of eleven. `String::with_capacity` works the same way. And if you use iterators, `collect` already does it on its own when the iterator knows its size: `(0..n).map(|i| i * i).collect::<Vec<_>>()` also asks for the memory once.

## Reusing buffers

If a loop creates a new `String` or `Vec` on every turn, you can create one outside and **empty** it with `clear()`, which keeps the memory:

```rust
use std::fmt::Write;

fn main() {
    let mut line = String::new();
    for level in 1..=3 {
        line.clear();
        write!(line, "level {level}: ").unwrap();
        for _ in 0..level {
            line.push('*');
        }
        println!("{line}");
    }
}
```

`write!` on a `String` (with the `std::fmt::Write` trait) writes with formatting **into** the buffer, instead of creating a new `String` like `format!` does.

## Take `&str`, not `String`

A function that only reads a text should take `&str`, not `String` (nor `&String`). Same with `&[T]` instead of `Vec<T>`:

```rust
fn is_shout(text: &str) -> bool {
    text.chars().any(char::is_alphabetic) && text == text.to_uppercase()
}

fn main() {
    let owned = String::from("CHARGE");
    println!("{} {}", is_shout(&owned), is_shout("hello"));
}
```

If it took `String`, a caller with a literal would have to create a `String` (an allocation) just for that, and a caller with a `String` would have to clone it or lose it. With `&str` both work without copying anything. The general rule: **borrow what you will only read; take ownership only of what you will keep.**

## `Cow`: copy only if needed

Sometimes a function almost never needs to modify its input, but sometimes it does. Always returning a `String` forces a copy in the easy case too. `std::borrow::Cow` (*clone on write*) represents "either a borrow, or an owned value":

```rust
use std::borrow::Cow;

fn normalize_spaces(text: &str) -> Cow<'_, str> {
    if text.contains('\t') {
        Cow::Owned(text.replace('\t', " "))
    } else {
        Cow::Borrowed(text)
    }
}

fn main() {
    for text in ["no tabs", "with\ttab"] {
        match normalize_spaces(text) {
            Cow::Borrowed(s) => println!("borrowed: {s}"),
            Cow::Owned(s) => println!("copied: {s}"),
        }
    }
}
```

- `Cow<'_, str>` is `Cow::Borrowed(&str)` or `Cow::Owned(String)`.
- In the common case (no tabs) no memory is requested: the same text is returned, borrowed.
- `Cow` implements `Deref`, so it is used like a normal `&str`: `normalize_spaces(t).len()`. And `into_owned()` gives you a `String` when you need one.

## Other quick tips

- A `clone()` in a hot loop deserves a second look: would a reference do?
- Chain `iter()` without intermediate `collect`s: each `collect` is an allocation.
- `Box<str>` and `Box<[T]>` take less space than `String` and `Vec<T>` when the contents will not grow anymore (they do not store the capacity).
- `Rc<str>` or `Arc<str>` for a text that is shared a lot and does not change: cloning them only bumps a counter.

None of these is mandatory. Apply them where the profiler tells you they matter, and leave the rest with the clearest code.

## Mission

A question about parameters, a few gaps with `Cow` and a function that escapes HTML, copying only when needed.
