---
title: "Data types"
summary: "Integers, decimals, booleans, characters, tuples and arrays."
zone: 1
order: 6
xp: 50
exercises: [types-float-quiz, types-overflow-quiz, types-fill-annot, types-average]
---

Every value in Rust has a **type**: it tells the compiler what kind of data it is and what you can do with it. Rust almost always **infers** it, but you can also write it yourself with `:`.

```rust
fn main() {
    let level = 3; // Rust infers i32
    let gold: u32 = 120; // type written by hand
    println!("Level {level}, gold {gold}");
}
```

Whatever follows `//` is a **comment**: Rust ignores it. It is for leaving notes to whoever reads the code.

## Integers

| Type | Values |
| --- | --- |
| `i32` | Signed integers, from about −2.1 billion to +2.1 billion. The default type. |
| `u32` | Unsigned integers (`u` for *unsigned*): from 0 to about 4.2 billion. |
| `i64`, `u64` | Like the ones above but much bigger. |
| `u8` | From 0 to 255. Perfect for a byte. |
| `usize` | The size of positions in memory. Used for indexes and lengths. |

An unsigned type cannot hold negative numbers. If you try, the compiler refuses to compile:

```rust compile_fail=E0600
fn main() {
    let small: u8 = -1;
    println!("{small}");
}
```

## Decimal numbers

Decimals use `f64` (the default type) or `f32`. You write them with a dot: `3.5`.

```rust
fn main() {
    let speed = 2.5; // f64
    let time = 4.0;
    println!("Distance: {}", speed * time);
}
```

Notice: an empty `{}` works too. Rust puts there the value that comes after the comma.

Rust does **not mix** integers and decimals unless you ask it to. To turn an integer into an `f64` you use `as`:

```rust
fn main() {
    let coins: i32 = 7;
    let half = coins as f64 / 2.0;
    println!("{half}");
}
```

And dividing two integers gives an integer: `7 / 2` is `3`, not `3.5`.

## Booleans and characters

- `bool` is `true` or `false`.
- `char` is a single character in single quotes: `'a'`, `'ñ'`, `'🦀'`.

```rust
fn main() {
    let has_key: bool = true;
    let symbol: char = '🦀';
    println!("Key? {has_key}. Symbol: {symbol}");
}
```

## Tuples and arrays

A **tuple** groups values of different types. You access them with `.0`, `.1`…

```rust
fn main() {
    let position: (i32, i32) = (3, -2);
    println!("x = {}, y = {}", position.0, position.1);
}
```

An **array** holds several values of the same type and its length is fixed. You access them with `[index]`, starting at 0:

```rust
fn main() {
    let scores = [10, 20, 30];
    println!("First: {}, number of elements: {}", scores[0], scores.len());
}
```

## Mission

Four challenges. The last one is a real function that works with decimals.
