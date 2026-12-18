---
title: "Splitting and cleaning text"
summary: "trim, split, lines, to_lowercase, replace and parse."
zone: 4
order: 4
xp: 60
exercises: [text-quiz, text-fill-split, text-receipt]
---

Handwritten shopping lists arrive at the market with extra spaces, stray capitals and line breaks. Before using a text you almost always have to **clean** it and **split** it. These methods work the same on `String` and on `&str`.

## Cleaning

```rust
fn main() {
    let raw = "   Cherry Tomato  ";
    let clean = raw.trim();
    println!("[{clean}]"); // [Cherry Tomato]
    println!("{}", clean.to_lowercase()); // cherry tomato
    println!("{}", clean.to_uppercase()); // CHERRY TOMATO
    println!("{}", clean.replace(" ", "-")); // Cherry-Tomato
}
```

- `trim()` removes spaces (and line breaks) at the start and the end. It returns a `&str` that points inside the original: it copies nothing.
- `to_lowercase()`, `to_uppercase()` and `replace(a, b)` create a new `String`, because the result may have a different size.

## Checking

```rust
fn main() {
    let item = "red apple";
    println!("{}", item.starts_with("red")); // true
    println!("{}", item.ends_with("green")); // false
    println!("{}", item.contains("d ap")); // true
    println!("{}", "".is_empty()); // true
}
```

## Splitting

`split(separator)` cuts the text into pieces every time it finds the separator. It gives the pieces one by one, so you go over them with `for`:

```rust
fn main() {
    let list = "bread,milk,eggs";
    for item in list.split(',') {
        println!("- {item}");
    }
}
```

Two very handy variants:

- `split_whitespace()` splits on any amount of spaces, and skips the empty pieces.
- `lines()` splits on line breaks.

```rust
fn main() {
    let note = "2 pears\n  5   plums  \n1 watermelon";
    for line in note.lines() {
        let mut words = line.split_whitespace();
        let amount = words.next();
        let fruit = words.next();
        println!("{amount:?} {fruit:?}");
    }
}
```

`next()` takes the pieces out one at a time, and returns `None` when there are none left. Notice that `split_whitespace` ignored the extra spaces on the second line.

## From text to number

You saw on the Farm that `parse` turns a text into a number and returns a `Result`, because the text may not be a number. Combined with `trim` and `split`, you can now read real data:

```rust
fn main() {
    let prices = "4, 7 ,x, 2";
    let mut total = 0;
    for piece in prices.split(',') {
        match piece.trim().parse::<u32>() {
            Ok(n) => total += n,
            Err(_) => println!("Ignoring '{}'", piece.trim()),
        }
    }
    println!("Total: {total}");
}
```

Without the `trim()`, `" 7 "` would not be a valid number: `parse` does not accept spaces.

## Mission

One question, one gap and the total of a shopping receipt.
