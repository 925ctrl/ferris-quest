---
title: "Functions"
summary: "Parameters, return values, and the difference between expressions and statements."
zone: 1
order: 7
xp: 60
exercises: [fn-semicolon-quiz, fn-fill-signature, fn-damage]
---

You already know `main`. You can create your own functions with `fn` to give a piece of code a name and reuse it:

```rust
fn greet_player() {
    println!("Welcome, adventurer!");
}

fn main() {
    greet_player();
    greet_player();
}
```

By convention, function and variable names in Rust are `snake_case`: lowercase, with words separated by `_`.

## Parameters

A function can receive data. Every **parameter** has its type, always:

```rust
fn show_hp(name: &str, hp: i32) {
    println!("{name} has {hp} hit points");
}

fn main() {
    show_hp("Ferris", 12);
}
```

`&str` is the type of a text in quotes. You will get to know it well in the Ownership Forest.

## Returning a value

After `->` you write the type the function returns. The **last expression**, without `;`, is the returned value:

```rust
fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    let result = double(21);
    println!("{result}");
}
```

## Expressions and statements

- An **expression** produces a value: `5`, `n * 2`, `double(3)`.
- A **statement** does something and produces no value: `let x = 5;`.

Putting `;` at the end turns an expression into a statement. That is why, if you write `n * 2;`, the function no longer returns anything and Rust complains:

```rust compile_fail=E0308
fn double(n: i32) -> i32 {
    n * 2;
}

fn main() {
    println!("{}", double(21));
}
```

The `mismatched types` error says it expected an `i32` and found `()`, the "empty value". The compiler even suggests: *remove this semicolon*.

There is also `return`, to leave early: `return n * 2;`. But in Rust it is usual to leave the last expression without `;`.

## Mission

The last challenge is a damage formula for the combat system.
