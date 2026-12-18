---
title: "More adapters"
summary: "zip, chain, take, skip, take_while, step_by, flat_map, windows and chunks."
zone: 7
order: 4
xp: 70
exercises: [adapt-quiz, adapt-fill, adapt-river]
---

At the Market you met `map`, `filter`, `enumerate` and `rev`. They are **adapters**: they take an iterator and give another one. There are many more, and combining them is like joining a river's tributaries. Here are the most useful ones.

## Joining: `zip` and `chain`

`zip` walks two iterators at once and gives pairs. It stops when the shorter one runs out:

```rust
fn main() {
    let names = ["Ana", "Luis", "Eva"];
    let fish = [3, 5, 2];
    for (name, count) in names.iter().zip(fish.iter()) {
        println!("{name} caught {count}");
    }
}
```

`chain` puts one iterator after another:

```rust
fn main() {
    let morning = [1, 2];
    let evening = [7, 8, 9];
    let all: Vec<u32> = morning.iter().chain(evening.iter()).copied().collect();
    println!("{all:?}"); // [1, 2, 7, 8, 9]
}
```

`copied()` turns an iterator of `&u32` into one of `u32`, copying each number. (For types that are not `Copy` there is `cloned()`.)

## Trimming: `take`, `skip`, `take_while`, `skip_while`, `step_by`

```rust
fn main() {
    let first: Vec<u32> = (1..).skip(2).take(3).collect();
    println!("{first:?}"); // [3, 4, 5]

    let depths = [1, 2, 5, 3, 8];
    let shallow: Vec<&u32> = depths.iter().take_while(|&&d| d < 4).collect();
    let rest: Vec<&u32> = depths.iter().skip_while(|&&d| d < 4).collect();
    println!("{shallow:?} {rest:?}"); // [1, 2] [5, 3, 8]

    let marks: Vec<u32> = (0..20).step_by(5).collect();
    println!("{marks:?}"); // [0, 5, 10, 15]
}
```

- `take(n)` and `skip(n)` count elements. `(1..)` is a range with no end: thanks to laziness, only the ones asked for are computed.
- `take_while` gives elements **while** the condition holds and stops at the first one that does not. Notice: the `3` does not come out even though it is less than 4, because the `5` already cut it off.
- `skip_while` does the opposite: it skips while the condition holds and gives everything else.
- `step_by(n)` gives one out of every `n`.

## Flattening: `flat_map` and `flatten`

When each element produces several, `flat_map` puts them all in a row:

```rust
fn main() {
    let words = ["river", "moon"];
    let letters: Vec<char> = words.iter().flat_map(|w| w.chars()).collect();
    println!("{letters:?}"); // ['r', 'i', 'v', 'e', 'r', 'm', 'o', 'o', 'n']

    let nets = vec![vec![1, 2], vec![], vec![3]];
    let fish: Vec<u32> = nets.into_iter().flatten().collect();
    println!("{fish:?}"); // [1, 2, 3]
}
```

`flatten` is for when you already have nested elements (a `Vec` of `Vec`s). It also flattens `Option`s: the `None`s disappear and the `Some`s are opened.

## Looking in groups: `windows` and `chunks`

These two are methods of **slices**, not of iterators, but they give iterators:

```rust
fn main() {
    let depths = [3, 5, 4, 8, 9];
    let rises = depths.windows(2).filter(|w| w[1] > w[0]).count();
    println!("{rises} rises"); // 3 rises

    let catches = [1, 2, 3, 4, 5];
    let totals: Vec<u32> = catches.chunks(2).map(|c| c.iter().sum()).collect();
    println!("{totals:?}"); // [3, 7, 5]
}
```

- `windows(n)` gives each group of `n` consecutive elements, overlapping: `[3, 5]`, `[5, 4]`, `[4, 8]`, `[8, 9]`. Ideal for comparing each element with the next one.
- `chunks(n)` splits the slice into pieces of `n` without overlapping. The last one may be shorter.

## Mission

One question, two gaps and the river's logbook.
