---
title: "Custom errors"
summary: "An error enum with data and a readable message with Display."
zone: 5
order: 5
xp: 70
exercises: [cerr-quiz, cerr-fill, cerr-bridge]
---

In the Struct Farm you saw that an error as an enum is better than a `String`: the caller can **decide** what to do for each case. Now you are going to build complete errors, with data inside and a message people can read.

## An enum with one case per failure

When reading the swamp's depth, three bad things can happen: nothing was written, it is not a number or it is too deep. Each one is a case, and each case keeps what is needed to explain it:

```rust
#[derive(Debug, PartialEq)]
enum DepthError {
    Empty,
    NotANumber(String),
    TooDeep(u32),
}

fn parse_depth(text: &str) -> Result<u32, DepthError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(DepthError::Empty);
    }
    let depth: u32 = text
        .parse()
        .map_err(|_| DepthError::NotANumber(text.to_string()))?;
    if depth > 100 {
        return Err(DepthError::TooDeep(depth));
    }
    Ok(depth)
}

fn main() {
    for input in ["40", "", "deep", "250"] {
        match parse_depth(input) {
            Ok(d) => println!("{d} meters"),
            Err(DepthError::Empty) => println!("you wrote nothing"),
            Err(DepthError::NotANumber(t)) => println!("'{t}' is not a number"),
            Err(DepthError::TooDeep(d)) => println!("{d} is too deep"),
        }
    }
}
```

Notice the `map_err(...)?`: `map_err` turns the `ParseIntError` into your `DepthError`, and `?` returns it if needed. It is the most common combination with custom errors.

## A message for people: `Display`

`{:?}` (Debug) shows the error the way a programmer sees it: `NotANumber("deep")`. For a message anyone can read, the type has to know how to print itself with `{}`. You get that by implementing `Display`:

```rust
use std::fmt;

#[derive(Debug)]
enum DepthError {
    Empty,
    NotANumber(String),
    TooDeep(u32),
}

impl fmt::Display for DepthError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DepthError::Empty => write!(f, "you did not write any depth"),
            DepthError::NotANumber(text) => write!(f, "'{text}' is not a number"),
            DepthError::TooDeep(d) => write!(f, "{d} meters is too deep"),
        }
    }
}

fn main() {
    let errors = [
        DepthError::Empty,
        DepthError::NotANumber("deep".to_string()),
        DepthError::TooDeep(250),
    ];
    for e in errors {
        println!("Error: {e}");
    }
}
```

`Display` is a **trait**: a list of methods a type promises to have. You will study them in depth in the Trait Tower; for now, keep the recipe:

- `impl fmt::Display for YourType { ... }` says "this is how `YourType` prints with `{}`".
- Inside always goes the `fmt` method with that exact signature.
- `write!(f, ...)` works like `format!`, but writes into `f`, the destination of the text.

Once implemented, you also get `to_string()` for free:

```rust
use std::fmt;

#[derive(Debug)]
struct Leak(u32);

impl fmt::Display for Leak {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "the boat is losing {} liters", self.0)
    }
}

fn main() {
    let message = Leak(3).to_string();
    println!("{message}"); // the boat is losing 3 liters
}
```

A good custom error has both: `Debug` for programmers (with `derive`) and `Display` for people (written by hand).

## Mission

One question, two gaps and the keeper of the rope bridge.
