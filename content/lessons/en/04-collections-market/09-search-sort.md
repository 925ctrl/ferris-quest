---
title: "Searching and sorting"
summary: "any, all, find, position, sort_by_key and dedup."
zone: 4
order: 9
xp: 70
exercises: [search-quiz, search-fill-any, search-ranking]
---

Last stop before the boss: asking a list questions. Is any product expensive? Are they all fresh? Where is the watermelon? Iterators answer each question in one line.

## `any` and `all`

`any` says whether **some** element meets the condition, and `all` whether **every** element does:

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    println!("{}", prices.iter().any(|&p| p > 10)); // true
    println!("{}", prices.iter().all(|&p| p > 1)); // true
    println!("{}", prices.iter().all(|&p| p < 10)); // false
}
```

Both stop as soon as they know the answer: `any` at the first `true`, `all` at the first `false`.

## `find` and `position`

`find` returns the **first** element that meets the condition, and `position` its position. Both give an `Option`, because maybe none of them meets it:

```rust
fn main() {
    let fruits = vec!["pear", "watermelon", "grape", "walnut"];
    let first_w = fruits.iter().find(|f| f.starts_with('w'));
    println!("{first_w:?}"); // Some("watermelon")

    let where_grape = fruits.iter().position(|&f| f == "grape");
    println!("{where_grape:?}"); // Some(2)

    let mango = fruits.iter().position(|&f| f == "mango");
    println!("{mango:?}"); // None
}
```

## Searching a list of structs

With structs you can see why this is so handy. The closure can look at any field:

```rust
#[derive(Debug)]
struct Item {
    name: String,
    price: u32,
}

fn main() {
    let stall = vec![
        Item { name: String::from("cheese"), price: 8 },
        Item { name: String::from("bread"), price: 2 },
    ];
    if let Some(item) = stall.iter().find(|item| item.price < 5) {
        println!("Cheap: {} at {}", item.name, item.price);
    }
}
```

## Sorting by a field

`sort()` works for numbers and texts, but a struct does not know how to sort itself. `sort_by_key` sorts by whatever the closure returns for each element:

```rust
#[derive(Debug)]
struct Item {
    name: String,
    price: u32,
}

fn main() {
    let mut stall = vec![
        Item { name: String::from("cheese"), price: 8 },
        Item { name: String::from("bread"), price: 2 },
        Item { name: String::from("honey"), price: 5 },
    ];
    stall.sort_by_key(|item| item.price);
    for item in &stall {
        println!("{} {}", item.price, item.name);
    }
}
```

To sort from highest to lowest, the simplest way is to sort and then call `reverse()`.

## Removing repeats

`dedup()` removes repeated elements that are **next to each other**. That is why it is almost always used after `sort()`, which puts equal ones together:

```rust
fn main() {
    let mut sold = vec!["grape", "bread", "grape", "honey", "bread"];
    sold.sort();
    sold.dedup();
    println!("{sold:?}"); // ["bread", "grape", "honey"]
}
```

## Mission

One question, one gap and the ranking of the market's stalls.
