---
title: "String and &str"
summary: "Rust's two kinds of text: one that grows and one that is borrowed."
zone: 2
order: 2
xp: 50
exercises: [string-kind-quiz, string-fill-push, string-shout]
---

Rust has two main kinds of text. You will see them everywhere, and they are perfect for understanding ownership.

## `&str`: fixed text

A text in quotes, such as `"Ferris"`, is a `&str`. Its letters are stored inside the program itself and **cannot change**. It is fast and convenient, but fixed.

```rust
fn main() {
    let zone: &str = "Ownership Forest";
    println!("You are in the {zone}");
}
```

## `String`: text that grows

A `String` keeps its letters on the heap, so it can grow and change. There are several ways to create one:

```rust
fn main() {
    let a = String::from("sword");
    let b = "shield".to_string();
    let c = String::new(); // empty
    println!("{a}, {b} and [{c}]");
}
```

To add text to it you use `push_str` (a text) and `push` (a single `char`). The variable has to be `mut`:

```rust
fn main() {
    let mut log = String::new();
    log.push_str("You found");
    log.push(' ');
    log.push_str("a potion");
    log.push('!');
    println!("{log}");
}
```

## Useful methods

- `len()`: the length in **bytes** (not letters: `"ñ"` takes 2 bytes).
- `is_empty()`: `true` if it holds nothing.
- `to_uppercase()` and `to_lowercase()`: return a new `String` in capitals or lowercase.

```rust
fn main() {
    let name = String::from("Ferris");
    let loud = name.to_uppercase();
    println!("{loud} has {} bytes", name.len());
    println!("Empty? {}", name.is_empty());
}
```

And you already know `format!`, which creates a new `String` from other texts.

## Which one do I use?

- `&str` for fixed texts and to **read** a text that belongs to someone else (you will see this with references).
- `String` when the text is **yours** and has to grow or change.

The `&` in `&str` is no accident: it means "borrowed". You will understand it fully in a few quests.

## Mission

Three challenges. In the last one, your function takes a `&str` and returns a new `String`.
