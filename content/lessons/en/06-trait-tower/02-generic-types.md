---
title: "Generic structs and enums"
summary: "Types with a <T> inside, impl<T> and methods only for some types."
zone: 6
order: 2
xp: 60
exercises: [gtype-quiz, gtype-fill, gtype-stack]
---

Generics are not just for functions. A struct or an enum can also have a placeholder type. In fact, you have been using them for zones: `Vec<T>`, `Option<T>`, `Result<T, E>` and `HashMap<K, V>` are generic.

## Generic structs

```rust
struct Pair<T> {
    left: T,
    right: T,
}

fn main() {
    let coins = Pair { left: 3, right: 8 };
    let names = Pair { left: "Ferris", right: "Corro" };
    println!("{} + {} = {}", coins.left, coins.right, coins.left + coins.right);
    println!("{} and {}", names.left, names.right);
}
```

`Pair<T>` says both fields have the **same** type `T`. That is why `Pair { left: 3, right: "eight" }` would not compile. If you want to allow different types, use two generics:

```rust
struct Labeled<T, U> {
    label: T,
    value: U,
}

fn main() {
    let a = Labeled { label: "height", value: 12.5 };
    let b = Labeled { label: 7, value: 'x' };
    println!("{}: {}", a.label, a.value);
    println!("{}: {}", b.label, b.value);
}
```

## Methods: `impl<T>`

To give methods to a generic type, the `impl` declares the generic too:

```rust
struct Pair<T> {
    left: T,
    right: T,
}

impl<T> Pair<T> {
    fn new(left: T, right: T) -> Self {
        Pair { left, right }
    }

    fn swap(self) -> Pair<T> {
        Pair { left: self.right, right: self.left }
    }
}

fn main() {
    let p = Pair::new(1, 2).swap();
    println!("{} {}", p.left, p.right); // 2 1
}
```

It reads "for any `T`, `Pair<T>` has these methods". The first `<T>` declares the generic and the second one uses it.

## Methods with conditions

Some methods only make sense if `T` can do something. Put the bound on the `impl` and those methods will only exist for the types that meet it:

```rust
struct Pair<T> {
    left: T,
    right: T,
}

impl<T: PartialOrd> Pair<T> {
    fn largest(&self) -> &T {
        if self.left >= self.right { &self.left } else { &self.right }
    }
}

impl Pair<f64> {
    fn average(&self) -> f64 {
        (self.left + self.right) / 2.0
    }
}

fn main() {
    let p = Pair { left: 3.0, right: 8.0 };
    println!("{} {}", p.largest(), p.average()); // 8 5.5
    let words = Pair { left: "toad", right: "heron" };
    println!("{}", words.largest()); // toad
}
```

`impl Pair<f64>` (without `<T>`) gives methods **only** to `Pair<f64>`: `words.average()` does not exist, because averaging two texts would make no sense.

## Generic enums

Now you can read the definition of `Option` and `Result` with no mystery:

```rust
pub enum Option<T> {
    Some(T),
    None,
}

pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

An `Option<u32>` is an `Option` where `T` is `u32`. `Result<u32, String>` uses `T = u32` and `E = String`. And you can make your own:

```rust
#[derive(Debug)]
enum Chest<T> {
    Locked,
    Open(T),
}

fn main() {
    let gold: Chest<u32> = Chest::Open(50);
    let empty: Chest<&str> = Chest::Locked;
    println!("{gold:?} {empty:?}");
}
```

## Mission

One question, one gap and a generic stack to keep anything in.
