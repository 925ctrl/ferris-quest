---
title: "Result methods"
summary: "unwrap_or, map, map_err, ok and ok_or: handling errors without match."
zone: 5
order: 2
xp: 60
exercises: [rmethods-quiz, rmethods-fill, rmethods-depth]
---

With `match` you can handle any `Result`, but writing a whole `match` for every small thing gets tiring. `Result` (and `Option`) come with methods for the most common cases. You already know `unwrap_or`; here are its friends.

## A default value: `unwrap_or`

It gives what is inside `Ok`, or the value you pass it if there is an `Err`:

```rust
fn main() {
    let good: u32 = "15".parse().unwrap_or(0);
    let bad: u32 = "fifteen".parse().unwrap_or(0);
    println!("{good} {bad}"); // 15 0
}
```

## Asking without opening: `is_ok` and `is_err`

Sometimes you only want to know whether it went well:

```rust
fn main() {
    let input = "3a";
    if input.parse::<u32>().is_err() {
        println!("'{input}' is not a number");
    }
}
```

## Transforming success: `map`

`map` applies a closure to the `Ok` value and leaves the `Err` as it is. That way you work with the value "as if" all went well, without losing the error:

```rust
fn main() {
    let doubled = "7".parse::<u32>().map(|n| n * 2);
    println!("{doubled:?}"); // Ok(14)

    let broken = "seven".parse::<u32>().map(|n| n * 2);
    println!("{broken:?}"); // Err(ParseIntError { kind: InvalidDigit })
}
```

## Transforming the error: `map_err`

`map_err` is the mirror of `map`: it changes the `Err` and leaves the `Ok`. It is used to turn a technical error into one that makes sense for your program:

```rust
fn parse_depth(text: &str) -> Result<u32, String> {
    text.parse::<u32>().map_err(|e| format!("'{text}' is not a depth: {e}"))
}

fn main() {
    println!("{:?}", parse_depth("8"));
    println!("{:?}", parse_depth("deep"));
}
```

It prints `Ok(8)` and `Err("'deep' is not a depth: invalid digit found in string")`. The error from `parse` (a `ParseIntError`) can be put into a text with `{e}`.

## Between `Option` and `Result`

- `ok()` turns a `Result` into an `Option`: `Ok(v)` becomes `Some(v)` and the error is thrown away.
- `ok_or(error)` does the opposite: `Some(v)` becomes `Ok(v)` and `None` becomes `Err(error)`.

```rust
fn main() {
    let maybe: Option<u32> = "12".parse().ok();
    println!("{maybe:?}"); // Some(12)

    let lanterns = ["red", "blue"];
    let found = lanterns.iter().position(|&l| l == "green").ok_or("there is no green lantern");
    println!("{found:?}"); // Err("there is no green lantern")
}
```

`ok_or` is very handy when a search returns an `Option` but your function returns a `Result`: the `None` does not say why, and with `ok_or` you add the explanation.

## Mission

One question, two gaps and a reader for the swamp's depths.
