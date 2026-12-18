---
title: "map, filter and collect"
summary: "Transforming and filtering lists by chaining iterators."
zone: 4
order: 8
xp: 70
exercises: [adapter-quiz, adapter-order, adapter-shopping]
---

Until now, to build a new list from another one you always wrote the same thing: an empty `Vec`, a `for`, an `if` and a `push`. Iterators have methods that do that work in a chain that reads from left to right.

## Closures in two lines

These methods take a **closure**: a small function with no name, written between vertical bars. You already saw one with `Option::map`.

```rust
fn main() {
    let double = |n: u32| n * 2;
    println!("{}", double(21)); // 42
}
```

`|n: u32| n * 2` means "take `n` and return `n * 2`". Rust almost always works out the type, so `|n| n * 2` is enough. You will see them in depth in the Functional River; for now, this is all you need.

## `map`: transforming every element

`map` applies the closure to every element and gives an iterator with the results. To store them in a `Vec` you finish with `collect()`:

```rust
fn main() {
    let prices = vec![4, 9, 2];
    let with_tax: Vec<u32> = prices.iter().map(|p| p + 1).collect();
    println!("{with_tax:?}"); // [5, 10, 3]
}
```

`collect()` can build several kinds of collection, so it needs to know which one you want: hence `let with_tax: Vec<u32>`.

## `filter`: keeping some

`filter` only lets through the elements for which the closure returns `true`:

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    let cheap: Vec<&u32> = prices.iter().filter(|p| **p < 5).collect();
    println!("{cheap:?}"); // [4, 2]
}
```

The two asterisks are there because `iter()` gives `&u32` and `filter` lends each element again, so the closure receives a `&&u32`. It is an annoying detail; the usual thing is to unpack it in the pattern and forget about it:

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    let cheap: Vec<u32> = prices.iter().filter(|&&p| p < 5).copied().collect();
    println!("{cheap:?}"); // [4, 2]
}
```

`copied()` turns each `&u32` into a `u32`, so the result is a plain `Vec<u32>`.

## Chaining

The good part comes with chaining. Every step is lazy: nothing is visited until the `collect` (or the `sum`, or the `for`) at the end, and then each element goes through the whole chain in one go:

```rust
fn main() {
    let note = "pear, ,GRAPE,  kiwi ";
    let items: Vec<String> = note
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect();
    println!("{items:?}"); // ["pear", "grape", "kiwi"]
}
```

Read it like a recipe: split on commas, clean each piece, drop the empty ones, lowercase them and store them. Compared to the equivalent loop, each step says what it does, not how.

## More than vectors

`collect` also builds a `String` from `char`s, or a `HashMap` from pairs:

```rust
use std::collections::HashMap;

fn main() {
    let shout: String = "hello".chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("{shout}"); // HELLO

    let stock: HashMap<&str, u32> = vec![("bread", 3), ("honey", 1)].into_iter().collect();
    println!("{:?}", stock.get("bread")); // Some(3)
}
```

And you do not have to collect: `filter` followed by `count`, or `map` followed by `sum`, give the result without building any list.

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    let expensive = prices.iter().filter(|&&p| p > 5).count();
    let doubled: u32 = prices.iter().map(|p| p * 2).sum();
    println!("{expensive} expensive, {doubled} if they cost double");
}
```

## Mission

One question, some lines to put in order and a shopping list to clean up.
