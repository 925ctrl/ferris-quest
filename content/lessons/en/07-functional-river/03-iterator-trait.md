---
title: "The Iterator trait"
summary: "How an iterator works inside and how to build your own."
zone: 7
order: 3
xp: 70
exercises: [itrait-quiz, itrait-order, itrait-fib]
---

At the Market you used iterators without asking where they came from. With what you learned in the Trait Tower you can now look inside: an iterator is any type that implements the `Iterator` trait.

## The trait, up close

Simplified, the standard library's trait looks like this:

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;
}
```

- `type Item` is an **associated type**, like the `Output` of `Add`: each iterator says which type of elements it gives.
- `next` is the only required method. It gives `Some(element)` while there are elements left and `None` when they run out. It takes `&mut self` because it has to remember where it is.

Everything else, `map`, `filter`, `sum`, `count`, `collect` and dozens more, are **default methods** built on top of `next`. You implement one and get them all.

## Your own iterator

A countdown that gives `n, n-1, ..., 1`:

```rust
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        Some(self.n + 1)
    }
}

fn main() {
    for x in (Countdown { n: 3 }) {
        println!("{x}...");
    }
    println!("Into the water!");
}
```

A `for` works with any `Iterator`: it calls `next` on each lap and stops at the first `None`. The parentheses around `Countdown { n: 3 }` stop Rust from mistaking its braces for the loop's.

## Every adapter, for free

Since `Countdown` implements `Iterator`, it already has every method you know:

```rust
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        Some(self.n + 1)
    }
}

fn main() {
    let odd_sum: u32 = Countdown { n: 10 }.filter(|x| x % 2 == 1).sum();
    println!("{odd_sum}"); // 25

    let doubled: Vec<u32> = Countdown { n: 4 }.map(|x| x * 2).collect();
    println!("{doubled:?}"); // [8, 6, 4, 2]
}
```

## Infinite iterators

Nothing forces `next` to return `None` some day. An iterator may never end; whoever uses it decides how many elements to take, for example with `take(n)`:

```rust
struct Ripples {
    size: u32,
}

impl Iterator for Ripples {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let current = self.size;
        self.size *= 2;
        Some(current)
    }
}

fn main() {
    let first: Vec<u32> = Ripples { size: 1 }.take(5).collect();
    println!("{first:?}"); // [1, 2, 4, 8, 16]
}
```

Since iterators are **lazy**, this does not hang: `take(5)` only asks for five elements and does not call `next` any more.

## `iter`, `iter_mut`, `into_iter`

Collections are not iterators, but they know how to create one. Remember from the Market:

- `v.iter()` gives `&T`: it lends each element.
- `v.iter_mut()` gives `&mut T`: it lends each element so you can change it.
- `v.into_iter()` gives `T`: it consumes the collection and hands over each element.

`for x in v` uses `into_iter()` underneath, and `for x in &v` uses `iter()`.

## Mission

One question, some shuffled lines and two iterators of your own, one of them endless.
