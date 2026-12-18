---
title: "fold, reduce and friends"
summary: "Consuming an iterator: fold, reduce, max_by_key, partition and collect into other types."
zone: 7
order: 5
xp: 70
exercises: [fold-quiz, fold-fill, fold-catch]
---

Adapters give another iterator; **consumers** walk the iterator to the end and give a result. You already know `sum`, `count`, `max`, `collect`, `any` and `find`. Here are the ones you are missing so you do not have to write any more loops by hand.

## `fold`: the universal consumer

`fold` carries an **accumulator**: it starts with an initial value and, for each element, a closure computes the new accumulator from the previous one and the element:

```rust
fn main() {
    let catches = [3, 5, 2];
    let total = catches.iter().fold(0, |acc, x| acc + x);
    println!("{total}"); // 10

    let words = ["river", "waterfall", "lake"];
    let longest = words.iter().fold("", |best, w| if w.len() > best.len() { w } else { best });
    println!("{longest}"); // waterfall
}
```

Step by step in the sum: `acc` starts at `0`; with `3` it becomes `3`; with `5`, `8`; with `2`, `10`. Almost any loop that accumulates something can be written with `fold`.

## `reduce`: fold without an initial value

`reduce` uses the first element as the initial accumulator. Since the list may be empty, it returns an `Option`:

```rust
fn main() {
    let depths = [4, 9, 2];
    let deepest = depths.iter().copied().reduce(|a, b| a.max(b));
    println!("{deepest:?}"); // Some(9)

    let empty: [u32; 0] = [];
    println!("{:?}", empty.iter().copied().reduce(|a, b| a.max(b))); // None
}
```

## The largest by something: `max_by_key`, `min_by_key`, `max_by`

```rust
struct Fish {
    kind: String,
    weight: f64,
}

fn main() {
    let catch = vec![
        Fish { kind: String::from("trout"), weight: 1.5 },
        Fish { kind: String::from("carp"), weight: 3.2 },
        Fish { kind: String::from("eel"), weight: 0.8 },
    ];

    let longest_name = catch.iter().max_by_key(|f| f.kind.len()).unwrap();
    println!("{}", longest_name.kind); // trout

    let heaviest = catch.iter().max_by(|a, b| a.weight.total_cmp(&b.weight)).unwrap();
    println!("{} {}", heaviest.kind, heaviest.weight); // carp 3.2
}
```

- `max_by_key(|x| key)` compares by the key the closure returns. The key must be sortable with `Ord`, so an `f64` will not do.
- For `f64` use `max_by`, which takes two elements and compares them. `total_cmp` compares two `f64`s giving a total order.
- On a tie, `max_by_key` and `max_by` give the **last** of the largest, and `min_by_key` and `min_by`, the **first** of the smallest.

## Splitting in two: `partition`

`partition` splits the elements into two collections according to a condition:

```rust
fn main() {
    let catches = [3, 12, 7, 1, 15];
    let (keep, release): (Vec<u32>, Vec<u32>) = catches.iter().partition(|&&c| c >= 5);
    println!("{keep:?} {release:?}"); // [12, 7, 15] [3, 1]
}
```

## `collect` into other things

`collect` does not only build `Vec`s. Depending on the type you ask for, it builds a `String`, a `HashMap` or, as you saw in the Swamp, a `Result`:

```rust
use std::collections::HashMap;

fn main() {
    let shout: String = "croak".chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("{shout}"); // CROAK

    let names = ["Ana", "Leo"];
    let fish = [3, 5];
    let by_name: HashMap<&str, u32> = names.iter().copied().zip(fish.iter().copied()).collect();
    println!("{:?}", by_name.get("Leo")); // Some(5)
}
```

An iterator of `(key, value)` pairs collects straight into a `HashMap`.

## Mission

One question, two gaps and the report of the day's catch.
