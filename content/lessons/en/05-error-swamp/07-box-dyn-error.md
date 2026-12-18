---
title: "The Error trait and Box<dyn Error>"
summary: "An error type that accepts any error."
zone: 5
order: 7
xp: 70
exercises: [dynerr-quiz, dynerr-fill, dynerr-pack]
---

Writing an enum with `From` for every error is the right thing in a library that others will use. But in a small program, or in `main`, sometimes you only want to say "anything can fail here; if it does, show the message". For that Rust has `Box<dyn Error>`.

## The `Error` trait

The standard library has a trait for "this is an error": `std::error::Error`. It asks for two things you already know how to give: that the type has `Debug` and `Display`. With that, implementing it is an empty line:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct TooDeep(u32);

impl fmt::Display for TooDeep {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} meters is too deep", self.0)
    }
}

impl Error for TooDeep {}

fn main() {
    let e = TooDeep(250);
    println!("{e}");
}
```

The standard library's errors, such as `ParseIntError`, already implement `Error`.

## `Box<dyn Error>`: a box for any error

`Box<dyn Error>` reads "a box with some error inside, no matter its type". You will see `Box` and `dyn` in depth in the Trait Tower and the Functional River; for now, use it as a catch-all error type:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct TooDeep(u32);

impl fmt::Display for TooDeep {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} meters is too deep", self.0)
    }
}

impl Error for TooDeep {}

fn read_depth(text: &str) -> Result<u32, Box<dyn Error>> {
    let depth: u32 = text.trim().parse()?;
    if depth == 0 {
        return Err("the depth cannot be 0".into());
    }
    if depth > 100 {
        return Err(Box::new(TooDeep(depth)));
    }
    Ok(depth)
}

fn main() {
    for input in ["40", "deep", "0", "250"] {
        match read_depth(input) {
            Ok(d) => println!("{d} meters"),
            Err(e) => println!("Error: {e}"),
        }
    }
}
```

Three ways to put an error in the box:

- `?` with any error that implements `Error`: here, the `ParseIntError` from `parse`. `?` uses `From` to put it in the box.
- `Box::new(your_error)` with your own error.
- `"text".into()` or `format!(...).into()`: a plain text also works as an error. `into()` is the other side of `From`: it turns the value into the type that is expected.

They all print the same way with `{}`, because they all implement `Display`.

## `main` with `Box<dyn Error>`

It is the usual way to write `main` when it can fail for different reasons:

```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let frogs: u32 = "7".parse()?;
    let weight: f64 = "2.5".parse()?;
    if frogs == 0 {
        return Err("there are no frogs".into());
    }
    println!("{} kg of frogs", frogs as f64 * weight);
    Ok(())
}
```

`"7".parse::<u32>()` fails with `ParseIntError` and `"2.5".parse::<f64>()` with `ParseFloatError`: different types, and the box takes both.

## Your own enum or the box?

- **Your own enum**: the caller can `match` and react to each case. Ideal in libraries and in code that needs to decide.
- **`Box<dyn Error>`**: quick to write, accepts everything, but the caller can only show the message. Ideal in `main`, scripts and prototypes.

## Mission

One question, two gaps and the explorer's backpack.
