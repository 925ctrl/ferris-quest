---
title: "Vec"
summary: "A list that grows: create, add and read elements."
zone: 4
order: 1
xp: 50
exercises: [vec-quiz, vec-fill-push, vec-affordable]
---

Welcome to the Collections Market. Everything here comes in heaps: baskets of fruit, queues of customers, price lists. To keep **several values of the same type** Rust has collections, and the most used one is `Vec<T>`, a *vector*: a list that can grow and shrink.

An array such as `[u32; 3]` always has the same size, fixed at compile time. A `Vec` keeps its elements on the heap and can grow while the program runs.

## Creating a Vec

There are two usual ways:

```rust
fn main() {
    let empty: Vec<u32> = Vec::new();
    let prices = vec![3, 5, 2];
    println!("{empty:?} {prices:?}");
}
```

- `Vec::new()` creates an empty vector. Since it has no elements, Rust cannot guess the type and you have to write it: `Vec<u32>`.
- `vec![...]` is a macro that creates a vector with those elements. Here Rust works out the type on its own.

All the elements are of the **same type**: a `Vec<u32>` only holds `u32`.

## Adding with `push`

`push` adds an element at the end. Since it changes the vector, the variable has to be `mut`:

```rust
fn main() {
    let mut basket = Vec::new();
    basket.push("apple");
    basket.push("pear");
    basket.push("grape");
    println!("{basket:?} has {} fruits", basket.len());
}
```

No type was needed here: the first `push` tells Rust it is a `Vec<&str>`. `len()` says how many elements there are.

## Reading elements

Just like arrays, elements are numbered from 0. There are two ways to read one:

```rust
fn main() {
    let prices = vec![3, 5, 2];

    let second = prices[1];
    println!("The second one costs {second}");

    match prices.get(10) {
        Some(price) => println!("The eleventh one costs {price}"),
        None => println!("There is no eleventh price"),
    }
}
```

- `prices[1]` gives the element directly.
- `prices.get(10)` returns an `Option<&u32>`: `Some` with a reference to the element, or `None` if that position does not exist.

Why two ways? Because they behave differently when you go past the end. With `[]`, the program **stops with a panic**:

```rust should_panic
fn main() {
    let prices = vec![3, 5, 2];
    let price = prices[10];
    println!("{price}");
}
```

Use `[]` when you know for sure the position exists, and `get` when it might not.

## A Vec owns its elements

A `Vec` follows the usual ownership rules: it owns what it holds, and when it goes out of scope it frees all its elements. If you store `String`s, `push` **moves** them into the vector:

```rust compile_fail=E0382
fn main() {
    let mut names = Vec::new();
    let fruit = String::from("mango");
    names.push(fruit);
    println!("{fruit}");
}
```

`fruit` no longer owns anything: the text now belongs to `names`.

## Functions that take a Vec

A function that only needs to **read** the list takes a slice, `&[T]`, just like in the Ownership Forest. A `&Vec<T>` turns into a `&[T]` on its own, so the same function works for vectors and arrays:

```rust
fn total(prices: &[u32]) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += price;
    }
    sum
}

fn main() {
    let prices = vec![3, 5, 2];
    println!("Total: {}", total(&prices));
    println!("Total: {}", total(&[1, 1]));
}
```

And a function that **creates** a new list returns it as a `Vec<T>`.

## Mission

One question, one gap and a function that fills a vector with what you can afford.
