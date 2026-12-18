---
title: "Errors in iterators"
summary: "collect into Result, filter_map and counting failures."
zone: 5
order: 8
xp: 70
exercises: [itererr-quiz, itererr-order, itererr-readings]
---

In the swamp there are sensors that write down the depth every hour on a line of text: `"4 8 15 16"`. Reading them with `map` and `parse` gives an iterator of `Result`s: one per number. What do you do with them? It depends on what you need.

## All or nothing: `collect` into a `Result`

If **a single** bad value spoils the whole list, collect into a `Result<Vec<_>, _>`:

```rust
use std::num::ParseIntError;

fn main() {
    let good: Result<Vec<u32>, ParseIntError> = "4 8 15"
        .split_whitespace()
        .map(|w| w.parse::<u32>())
        .collect();
    println!("{good:?}"); // Ok([4, 8, 15])

    let bad: Result<Vec<u32>, ParseIntError> = "4 eight 15"
        .split_whitespace()
        .map(|w| w.parse::<u32>())
        .collect();
    println!("{bad:?}"); // Err(ParseIntError { kind: InvalidDigit })
}
```

`collect` is clever: if you ask it for a `Result<Vec<T>, E>`, it keeps putting the `Ok`s into the vector and, at the first `Err`, it stops and returns that error. That makes it a perfect fit with `?`:

```rust
use std::num::ParseIntError;

fn deepest(text: &str) -> Result<u32, ParseIntError> {
    let depths = text
        .split_whitespace()
        .map(|w| w.parse::<u32>())
        .collect::<Result<Vec<u32>, _>>()?;
    Ok(depths.into_iter().max().unwrap_or(0))
}

fn main() {
    println!("{:?}", deepest("4 8 15 16")); // Ok(16)
    println!("{:?}", deepest("4 ?? 15")); // Err(...)
}
```

`collect::<Type>()` is another way to tell `collect` what to build, without annotating the variable. Those `::<>` are called the *turbofish*. The `_` lets Rust work out the error type.

## Keeping the good ones: `filter_map`

If bad values are simply ignored, use `filter_map`. Its closure returns an `Option`: the `Some`s go through (already unwrapped) and the `None`s are dropped. With `ok()` you turn each `Result` into an `Option`:

```rust
fn main() {
    let readings: Vec<u32> = "4 ?? 15 broken 16"
        .split_whitespace()
        .filter_map(|w| w.parse().ok())
        .collect();
    println!("{readings:?}"); // [4, 15, 16]
}
```

It is a `filter` and a `map` at the same time.

## Counting the failures

Sometimes you want to know how many failed, for example to warn about a broken sensor:

```rust
fn main() {
    let broken = "4 ?? 15 broken 16"
        .split_whitespace()
        .filter(|w| w.parse::<u32>().is_err())
        .count();
    println!("{broken} broken readings"); // 2 broken readings
}
```

## Which one to pick

- `collect::<Result<Vec<_>, _>>()`: the data has to be perfect. One failure, everything fails.
- `filter_map(|x| x.parse().ok())`: failures are silently ignored.
- `filter(... is_err()).count()`: you want to know how many failed.

Silently ignoring errors is handy, but dangerous: if you do it, do it on purpose.

## Mission

One question, some shuffled lines and the sensor reader.
