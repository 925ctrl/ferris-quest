---
title: "? with Option and in main"
summary: "The same shortcut for missing values, and a main that can fail."
zone: 5
order: 4
xp: 60
exercises: [qopt-quiz, qopt-fill, qopt-grid]
---

`?` is not just for `Result`. It also works with `Option`, inside a function that returns `Option`:

- If it is `Some(value)`, the expression is worth `value` and the function goes on.
- If it is `None`, the function ends and returns `None`.

## Chains of things that may be missing

You want the initial of the first word of a text, in uppercase. There may be no words, and there may be... well, with `?` you do not have to think about every case:

```rust
fn first_initial(text: &str) -> Option<char> {
    let word = text.split_whitespace().next()?;
    let c = word.chars().next()?;
    Some(c.to_ascii_uppercase())
}

fn main() {
    println!("{:?}", first_initial("  dark swamp")); // Some('D')
    println!("{:?}", first_initial("   ")); // None
}
```

`to_ascii_uppercase()` turns a plain letter into uppercase. If `split_whitespace().next()` gives `None`, the function returns `None` on that very line.

Another classic example: reading a cell of a map stored as a `Vec` of rows. `get` returns `Option`, so `?` fits perfectly:

```rust
fn cell(grid: &[Vec<u32>], row: usize, col: usize) -> Option<u32> {
    let line = grid.get(row)?;
    line.get(col).copied()
}

fn main() {
    let swamp = vec![vec![1, 2, 3], vec![4, 5, 6]];
    println!("{:?}", cell(&swamp, 1, 2)); // Some(6)
    println!("{:?}", cell(&swamp, 5, 0)); // None
}
```

## They do not mix

In a function that returns `Option`, `?` only works with `Option`; in one that returns `Result`, only with `Result`:

```rust compile_fail=E0277
fn parse_first(text: &str) -> Option<u32> {
    let word = text.split_whitespace().next()?;
    let n: u32 = word.parse()?;
    Some(n)
}

fn main() {
    println!("{:?}", parse_first("7 frogs"));
}
```

`parse` returns a `Result` and the function returns `Option`: what would `?` do with the error? To cross from one side to the other, use what you saw two lessons ago: `.ok()?` turns the `Result` into an `Option` before the `?`:

```rust
fn parse_first(text: &str) -> Option<u32> {
    let word = text.split_whitespace().next()?;
    let n: u32 = word.parse().ok()?;
    Some(n)
}

fn main() {
    println!("{:?}", parse_first("7 frogs")); // Some(7)
    println!("{:?}", parse_first("seven frogs")); // None
}
```

The other way round, in a function that returns `Result`, use `.ok_or(error)?` on an `Option`.

## A `main` that returns `Result`

Earlier you saw that `?` does not compile in a normal `main`. But `main` can also return a `Result`:

```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let frogs: u32 = "7".parse()?;
    let flies: u32 = "21".parse()?;
    println!("Each frog eats {} flies", flies / frogs);
    Ok(())
}
```

- `()` (read "unit") is the type of "nothing": when all goes well, `main` has nothing to return, so it ends with `Ok(())`.
- If any `?` finds an error, `main` ends, Rust prints `Error: ` followed by the error, and the program finishes with a failure code.

It is a handy way to write small programs without filling `main` with `match`es.

## Mission

One question, three gaps and a map explorer that does not step off the edge.
