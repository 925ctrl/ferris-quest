---
title: "References and borrowing"
summary: "Using a value without keeping it: &."
zone: 2
order: 6
xp: 60
exercises: [ref-quiz, ref-fill-borrow, ref-count-vowels]
---

A **reference** lets you use a value without owning it. You create one with `&`, and creating a reference is called **borrowing**.

```rust
fn count_letters(text: &String) -> usize {
    text.len()
}

fn main() {
    let spell = String::from("Fireball");
    let n = count_letters(&spell);
    println!("{spell} has {n} bytes");
}
```

`&spell` lends the text to the function. Since `count_letters` is not the owner, it frees nothing when it ends, and `spell` is still valid afterwards.

```text
   text ──► spell ──► "Fireball" (heap)
 (borrow)  (owner)
```

## References cannot change the value

Like variables, references are immutable by default. You cannot modify what you borrow:

```rust compile_fail=E0596
fn add_power(text: &String) {
    text.push_str("!!!");
}

fn main() {
    let spell = String::from("Fireball");
    add_power(&spell);
    println!("{spell}");
}
```

The error is `cannot borrow *text as mutable, as it is behind a & reference`. To change it you need a mutable reference, in the next quest.

## Prefer `&str` to `&String`

In practice, functions that only read a text take `&str`, not `&String`. That way they accept both: a `&String` turns into a `&str` on its own, and texts in quotes already are `&str`.

```rust
fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let owned = String::from("attack");
    println!("{}", shout(&owned));
    println!("{}", shout("defend"));
}
```

## Going through the letters

To check a text letter by letter, `.chars()` gives you each `char` in order and is used with `for`:

```rust
fn main() {
    let word = "rust";
    for c in word.chars() {
        println!("{c}");
    }
}
```

## Mission

A question, a gap to fill and a function that counts the vowels of a borrowed text.
