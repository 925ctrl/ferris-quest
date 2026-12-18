---
title: "Converting errors with From"
summary: "How ? turns one error into another, and how to teach it."
zone: 5
order: 6
xp: 70
exercises: [from-quiz, from-fill, from-recipe]
---

A witch lives in the swamp who writes down her potions like this: `"toad eye: 3"`. Reading a line can fail in two ways: the colon may be missing (your own error) or the amount may not be a number (a `ParseIntError` from `parse`). Your function can only return **one** error type. How do both fit?

## The problem

If your error is your own enum, `?` does not know how to put a `ParseIntError` into it:

```rust compile_fail=E0277
#[derive(Debug)]
enum RecipeError {
    MissingColon,
    BadAmount,
}

fn parse_ingredient(line: &str) -> Result<u32, RecipeError> {
    let (_, amount) = line.split_once(':').ok_or(RecipeError::MissingColon)?;
    let amount = amount.trim().parse::<u32>()?;
    Ok(amount)
}

fn main() {
    println!("{:?}", parse_ingredient("toad eye: 3"));
    println!("{:?}", RecipeError::BadAmount);
}
```

The compiler says `?` cannot convert the error to `RecipeError`. You could put a `map_err` on every `parse`, but there is a better way.

## What `?` really does

So far we told you that `?` does `Err(e) => return Err(e)`. It actually takes one more small step:

```text
Err(e) => return Err(From::from(e))
```

`From` is the conversions trait: `From::from(e)` turns `e` into the function's error type. You have been using it since the first zone: `String::from("hello")` turns a `&str` into a `String`. If you teach your error how to be built **from** a `ParseIntError`, `?` will use it on its own.

## Implementing `From`

```rust
use std::num::ParseIntError;

#[derive(Debug)]
enum RecipeError {
    MissingColon,
    BadAmount(ParseIntError),
}

impl From<ParseIntError> for RecipeError {
    fn from(e: ParseIntError) -> Self {
        RecipeError::BadAmount(e)
    }
}

fn parse_ingredient(line: &str) -> Result<(String, u32), RecipeError> {
    let (name, amount) = line.split_once(':').ok_or(RecipeError::MissingColon)?;
    let amount: u32 = amount.trim().parse()?;
    Ok((name.trim().to_string(), amount))
}

fn main() {
    for line in ["toad eye: 3", "snail slime", "mushroom: lots"] {
        match parse_ingredient(line) {
            Ok((name, amount)) => println!("{amount} x {name}"),
            Err(RecipeError::MissingColon) => println!("missing ':' in '{line}'"),
            Err(RecipeError::BadAmount(e)) => println!("bad amount in '{line}': {e}"),
        }
    }
}
```

- `impl From<ParseIntError> for RecipeError` reads "this is how a `RecipeError` is made from a `ParseIntError`".
- `from` takes the original error and returns `Self`, which here is `RecipeError`.
- The `BadAmount` case keeps the `ParseIntError` inside, so no information is lost.

Now the `?` after `parse()` works: it sees a `ParseIntError`, calls `RecipeError::from` and returns the result.

## Two roads to the same place

For each error that is not yours you can choose:

- `map_err(...)` on the spot: good if it only happens once, or if each spot needs a different error.
- `impl From`: good if the same error type shows up in many places. You write it once and every `?` uses it.

Both can be mixed in the same function, as above: `ok_or` for your own case and `From` for the one from `parse`.

## Mission

One question, two gaps and the witch's recipe book.
