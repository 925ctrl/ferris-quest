---
title: "Designing errors"
summary: "Library and application errors: enums with Display, Error and source, #[non_exhaustive], and when a panic is the right call."
zone: 12
order: 6
xp: 80
exercises: [errdesign-quiz, source-fill, config-errors]
---

In the Error Swamp you learned to **use** `Result`, `?` and your own error types. At the summit it is time to **design** them: deciding what information an error carries, who will read it and what they will be able to do with it. The answer changes depending on whether you are writing a library or an application.

## Libraries: errors that can be inspected

Users of your library need to **decide** what to do with each error: retry, warn the user, fall back to a default value. For that, the error has to be a concrete type, usually an `enum` with one variant per cause, implementing `Debug`, `Display` and `std::error::Error`:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
#[non_exhaustive]
pub enum LoadError {
    Empty,
    BadNumber { line: usize, source: ParseIntError },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoadError::Empty => write!(f, "the file is empty"),
            LoadError::BadNumber { line, .. } => write!(f, "line {line} is not a number"),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LoadError::BadNumber { source, .. } => Some(source),
            LoadError::Empty => None,
        }
    }
}

pub fn load_scores(text: &str) -> Result<Vec<u32>, LoadError> {
    if text.trim().is_empty() {
        return Err(LoadError::Empty);
    }
    text.lines()
        .enumerate()
        .map(|(i, line)| line.trim().parse().map_err(|source| LoadError::BadNumber { line: i + 1, source }))
        .collect()
}

fn main() {
    println!("{:?}", load_scores("10\n20"));
    let err = load_scores("10\ntwenty").unwrap_err();
    println!("{err}");
    if let Some(cause) = err.source() {
        println!("  caused by: {cause}");
    }
}
```

The important pieces:

- **`Display`** is the message for people: short, lowercase, no final period and **without repeating the cause**, because the cause is told separately.
- **`source()`** returns the error that caused this one, if any. That forms a **chain** of errors: "line 2 is not a number" → "invalid digit found in string". Whoever shows the error can walk the whole chain.
- **`#[non_exhaustive]`** forces anyone who `match`es on your enum outside your crate to add a `_` arm. That way you can add variants in the future without it being a breaking change (remember semver, from the workshop).
- Variants with data (`line`) give context that a text string would not give in a usable way.

Writing `Display` and `source` by hand is repetitive, which is why almost every library uses the **thiserror** crate, which generates them with a derive: `#[error("line {line} is not a number")]` above each variant and `#[source]` on the cause field.

## Applications: errors that get reported

In an application (a binary), you almost never `match` on errors: you report them and exit. What matters is that the message explains **what you were doing** when it failed. For that, `Box<dyn Error>` is enough, as it accepts any error thanks to `?`:

```rust
use std::error::Error;

fn parse_port(text: &str) -> Result<u16, Box<dyn Error>> {
    let port: u16 = text.trim().parse()?;
    if port < 1024 {
        return Err(format!("port {port} is reserved").into());
    }
    Ok(port)
}

fn main() {
    for input in ["8080", "80", "abc"] {
        match parse_port(input) {
            Ok(port) => println!("port {port}"),
            Err(e) => println!("error with {input:?}: {e}"),
        }
    }
}
```

The **anyhow** crate is the comfortable version of this for applications: an `anyhow::Error` type with `.context("reading the configuration")` to add layers of context to the chain. The community's rule of thumb: **thiserror in libraries, anyhow in applications**.

## An alias to avoid repetition

If every function in your module returns the same error, a type alias cuts the noise. The standard library does it with `std::io::Result<T>`:

```rust
#[derive(Debug)]
pub enum DbError {
    NotFound(u32),
}

pub type Result<T> = std::result::Result<T, DbError>;

pub fn find_user(id: u32) -> Result<&'static str> {
    match id {
        1 => Ok("ferris"),
        _ => Err(DbError::NotFound(id)),
    }
}

fn main() {
    println!("{:?} {:?}", find_user(1), find_user(7));
}
```

## Error or panic?

- **`Result`** for what can happen even when the program is well written: a file that does not exist, malformed user input, the network being down.
- **`panic!`** for what means **the program has a bug**: a broken invariant, an index that "cannot" be out of range. A panic says "this should not be possible; fix it".

A library should not panic on valid input from its caller. If a function can panic (like `slice[i]` or `unwrap`), document it in a `# Panics` section, and consider offering the version that returns `Option` or `Result` (like `slice.get(i)`). And in an application, `expect("reason")` is better than `unwrap()`: if it ever fires, the message explains what you thought would never happen.

## Mission

A question about where to use each style, a few gaps in a `source()` and the summit's configuration parser, with well-designed errors.
