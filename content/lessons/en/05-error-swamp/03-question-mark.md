---
title: "The ? operator"
summary: "Passing the error up with a single character."
zone: 5
order: 3
xp: 70
exercises: [question-quiz, question-order, question-total]
---

Many times a function does not know what to do with an error, and the best thing is to **return** it to whoever called it. With `match` it is done like this:

```rust
use std::num::ParseIntError;

fn total(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x = match a.parse::<u32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    let y = match b.parse::<u32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    Ok(x + y)
}

fn main() {
    println!("{:?}", total("2", "3")); // Ok(5)
    println!("{:?}", total("2", "three")); // Err(ParseIntError { kind: InvalidDigit })
}
```

`ParseIntError` is the error type `parse` returns when it reads whole numbers. It lives in `std::num`, hence the `use`.

Both `match`es say the same thing: "if it is `Ok`, give me the value; if it is `Err`, leave the function returning that error". It is so common that Rust has an operator just for it.

## `?`

Put `?` after a `Result` and it does exactly that `match`:

```rust
use std::num::ParseIntError;

fn total(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x: u32 = a.parse()?;
    let y: u32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", total("2", "3")); // Ok(5)
    println!("{:?}", total("2", "three")); // Err(ParseIntError { kind: InvalidDigit })
}
```

- If it is `Ok(value)`, the expression is worth `value` and the function goes on.
- If it is `Err(e)`, the function ends right there and returns `Err(e)`.

Notice that the end is still `Ok(x + y)`: `?` takes the values out, but the function has to return a `Result`.

It can be chained inside expressions:

```rust
use std::num::ParseIntError;

fn total(a: &str, b: &str) -> Result<u32, ParseIntError> {
    Ok(a.trim().parse::<u32>()? + b.trim().parse::<u32>()?)
}

fn main() {
    println!("{:?}", total(" 4", "5 ")); // Ok(9)
}
```

## In a loop

`?` also works inside a `for`: at the first error, the whole function stops.

```rust
use std::num::ParseIntError;

fn total_all(items: &[&str]) -> Result<u32, ParseIntError> {
    let mut sum = 0;
    for item in items {
        sum += item.parse::<u32>()?;
    }
    Ok(sum)
}

fn main() {
    println!("{:?}", total_all(&["1", "2", "3"])); // Ok(6)
    println!("{:?}", total_all(&["1", "x", "3"])); // Err(...)
}
```

## Only where an error can be returned

`?` needs to be able to leave the function with an `Err`. If the function does not return `Result`, it does not compile:

```rust compile_fail=E0277
fn main() {
    let n: u32 = "5".parse()?;
    println!("{n}");
}
```

The compiler explains that `?` can only be used in a function that returns `Result` or `Option`. Here `main` returns nothing. In the next lesson you will see how to fix it.

Also, the error that comes out of `?` has to fit the function's error type. With a single error type, as here, there is no problem; mixing several types is something you will solve later in the swamp.

## Mission

One question, some shuffled lines and an adder that does not swallow errors.
