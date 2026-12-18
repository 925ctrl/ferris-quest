---
title: "String in depth"
summary: "UTF-8, bytes and chars: why you cannot write text[0]."
zone: 4
order: 3
xp: 60
exercises: [utf8-quiz, string-fill-concat, string-initials]
---

In the Ownership Forest you met `String` and `&str`. Now it is time to understand **how** they store text, because it explains a few things that are surprising at first.

## A String is a list of bytes

Inside, a `String` is a `Vec<u8>`: a list of bytes. The text is stored as **UTF-8**, the encoding that lets you write any language. In UTF-8, each character takes between 1 and 4 bytes:

```rust
fn main() {
    println!("{}", "hola".len()); // 4
    println!("{}", "piña".len()); // 5
    println!("{}", "🦀".len()); // 4
}
```

`len()` counts **bytes**, not letters. The `ñ` takes 2 bytes and the crab 4.

## You cannot index a String

Since a letter can take several bytes, Rust does not let you ask for "the letter at position 0" with `[]`:

```rust compile_fail=E0277
fn main() {
    let fruit = String::from("piña");
    let first = fruit[0];
    println!("{first}");
}
```

What should `fruit[2]` return? In `"piña"`, byte 2 is only the first half of the `ñ`. Rather than giving you half a character, Rust does not compile.

## Looping over chars

To work letter by letter use `chars()`, which gives each character as a `char`:

```rust
fn main() {
    let word = "piña";
    for c in word.chars() {
        print!("[{c}] ");
    }
    println!();
    println!("{} letters", word.chars().count()); // 4
}
```

`chars().count()` does count letters. If you ever need the bytes, there is `bytes()`.

For the first letter you do not need a loop: `chars().next()` gives an `Option<char>`, which is `None` if the text is empty.

```rust
fn main() {
    let word = "ñame";
    match word.chars().next() {
        Some(c) => println!("It starts with {c}"),
        None => println!("It is empty"),
    }
}
```

## Joining texts

You already know `push_str`. There are two other ways to join texts:

```rust
fn main() {
    let fruit = String::from("mango");
    let sale = fruit + " ripe";
    println!("{sale}");

    let a = "bread";
    let b = "cheese";
    let lunch = format!("{a} with {b}");
    println!("{lunch}");
}
```

- `+` takes a `String` on the left and a `&str` on the right. Careful! It **takes** the `String` on the left: after `fruit + ...`, `fruit` is no longer valid.
- `format!` works like `println!`, but returns a `String` instead of printing it. It takes nothing, and with more than two pieces it is much more readable.

To add a single character, `push`:

```rust
fn main() {
    let mut tag = String::from("sale");
    tag.push('!');
    println!("{tag}");
}
```

Mind the quotes: `'!'` in single quotes is a `char`; `"!"` in double quotes is a `&str`.

## Mission

One question about bytes, one gap and the initials of the market's customers.
