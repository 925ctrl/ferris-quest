---
title: "Variables and mutability"
summary: "let, mut, constants and shadowing."
zone: 1
order: 5
xp: 50
exercises: [vars-mut-quiz, vars-fill-mut, vars-coins]
---

A **variable** is a name for a value. In Rust you create one with `let`:

```rust
fn main() {
    let coins = 10;
    println!("I have {coins} coins");
}
```

Inside the braces of `println!` you can put a variable's name and Rust will show its value.

## Immutable by default

In Rust, a variable **cannot change** once it is created. If you try, the compiler stops you:

```rust compile_fail=E0384
fn main() {
    let coins = 10;
    coins = 15;
    println!("{coins}");
}
```

The error says `cannot assign twice to immutable variable`. This way Rust prevents a value from changing without you noticing.

## `mut`: when you do want it to change

If a variable has to change, say so with `mut`:

```rust
fn main() {
    let mut coins = 10;
    println!("Before: {coins}");
    coins = coins + 5;
    println!("After: {coins}");
}
```

`coins = coins + 5` reads "coins now holds what it held plus 5". You can also write `coins += 5`.

## Constants

A **constant** never changes and you always write its type. By convention its name is in CAPITALS:

```rust
const MAX_LEVEL: u32 = 100;

fn main() {
    println!("The maximum level is {MAX_LEVEL}");
}
```

(`u32` is a kind of number; you will see them in the next quest.)

## Shadowing

You can create a new variable with the same name as an earlier one. The new one "hides" the old one: that is called **shadowing**.

```rust
fn main() {
    let hp = 5;
    let hp = hp * 2;
    println!("Hit points: {hp}");
}
```

It is not the same as `mut`: with `let` you create a new variable each time.

## Mission

Beat the three challenges. In the last one, the code does not compile: fix it.
