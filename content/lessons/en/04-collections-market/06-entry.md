---
title: "The entry API"
summary: "Counting and grouping with entry and or_insert."
zone: 4
order: 6
xp: 70
exercises: [entry-quiz, entry-fill-count, entry-tally]
---

A classic use of `HashMap` is **counting**: how many times each fruit was sold, how many times each word appears. The idea is always the same: if the key is not there, start at 0; if it is, add 1.

With what you already know, it would look like this:

```rust
use std::collections::HashMap;

fn main() {
    let sales = ["grape", "kiwi", "grape", "grape"];
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for fruit in sales {
        let current = counts.get(fruit).copied().unwrap_or(0);
        counts.insert(fruit, current + 1);
    }
    println!("{:?}", counts.get("grape")); // Some(3)
}
```

It works, but it looks the key up twice (once in `get` and once in `insert`) and it does not read very well.

## `entry` and `or_insert`

`entry(key)` looks at that key's slot, whether it is taken or not. And `or_insert(value)` says "if it is empty, put this value there". The best part: it returns a **mutable reference** (`&mut`) to the value left in the map, whether it is the one already there or the one you just put.

```rust
use std::collections::HashMap;

fn main() {
    let sales = ["grape", "kiwi", "grape", "grape"];
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for fruit in sales {
        let count = counts.entry(fruit).or_insert(0);
        *count += 1;
    }
    println!("{:?}", counts.get("grape")); // Some(3)
    println!("{:?}", counts.get("kiwi")); // Some(1)
}
```

`count` is a `&mut u32`, so with `*count += 1` you change the number inside the map. It is so common that it is usually written on one line:

```rust
use std::collections::HashMap;

fn main() {
    let mut counts = HashMap::new();
    for word in "a b a c a".split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("{:?}", counts.get("a")); // Some(3)
}
```

## Inserting only when missing

`or_insert` does not touch a value that already exists. That is handy for "keep the first one that arrives":

```rust
use std::collections::HashMap;

fn main() {
    let mut first_buyer = HashMap::new();
    first_buyer.entry("melon").or_insert("Ana");
    first_buyer.entry("melon").or_insert("Luis");
    println!("{:?}", first_buyer.get("melon")); // Some("Ana")
}
```

## Grouping into lists

The value can be anything, including a `Vec`. That is how you group elements by a key:

```rust
use std::collections::HashMap;

fn main() {
    let stalls = [("fruit", "pear"), ("bread", "baguette"), ("fruit", "grape")];
    let mut by_kind: HashMap<&str, Vec<&str>> = HashMap::new();
    for (kind, item) in stalls {
        by_kind.entry(kind).or_insert(Vec::new()).push(item);
    }
    println!("{:?}", by_kind.get("fruit")); // Some(["pear", "grape"])
}
```

`or_insert(Vec::new())` gives a `&mut Vec`, and you call `push` on it directly.

## Mission

One question, one gap and the tally of the day's sales.
