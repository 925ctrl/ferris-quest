---
title: "Result"
summary: "Operations that can fail: Ok or Err."
zone: 3
order: 9
xp: 70
exercises: [result-quiz, result-fill-err, result-sell]
---

`Option` is for when a value may be missing. But when an operation **fails**, you usually want to know **why**. For that there is another enum in the standard library:

```rust
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(value)`: everything went well, and here is the result (of type `T`).
- `Err(error)`: something failed, and here is the explanation (of type `E`).

Like `Option`, `Result`, `Ok` and `Err` are always available.

```rust
fn buy_seeds(coins: u32, price: u32) -> Result<u32, String> {
    if coins >= price {
        Ok(coins - price)
    } else {
        Err(format!("You are {} coins short", price - coins))
    }
}

fn main() {
    println!("{:?}", buy_seeds(50, 20));
    println!("{:?}", buy_seeds(10, 20));
}
```

It prints `Ok(30)` and `Err("You are 10 coins short")`.

## Handling both cases

Like any enum, you read it with `match`:

```rust
fn buy_seeds(coins: u32, price: u32) -> Result<u32, String> {
    if coins >= price {
        Ok(coins - price)
    } else {
        Err(format!("You are {} coins short", price - coins))
    }
}

fn main() {
    match buy_seeds(10, 20) {
        Ok(left) => println!("Bought. You have {left} coins left"),
        Err(reason) => println!("Could not buy: {reason}"),
    }
}
```

## Errors as enums

A `String` as the error is fine to start with, but the caller cannot **decide** anything by looking at a text. It is better for the error to be an enum with one case for each way of failing:

```rust
#[derive(Debug, PartialEq)]
enum ShopError {
    NotEnoughCoins,
    OutOfStock,
}

fn buy(coins: u32, stock: u32) -> Result<u32, ShopError> {
    if stock == 0 {
        return Err(ShopError::OutOfStock);
    }
    if coins < 10 {
        return Err(ShopError::NotEnoughCoins);
    }
    Ok(coins - 10)
}

fn main() {
    println!("{:?}", buy(50, 3));
    println!("{:?}", buy(5, 3));
    println!("{:?}", buy(50, 0));
}
```

## Turning texts into numbers

Many standard library functions return `Result`. For example, `parse` turns a text into a number, and it can fail if the text is not a number:

```rust
fn main() {
    let good: Result<u32, _> = "42".parse();
    let bad: Result<u32, _> = "forty".parse::<u32>();
    println!("{good:?}");
    println!("{}", bad.is_err());
}
```

(The `_` asks Rust to infer the error type. And `parse::<u32>()` is another way to say what type to convert to.)

`unwrap_or`, `map`, `is_ok` and `is_err` work just like in `Option`. In the Error Swamp you will learn the `?` operator, which makes passing errors upwards very comfortable.

## Mission

One question, one gap and a shop that turns down impossible sales.
