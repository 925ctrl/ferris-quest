---
title: "Mutable references"
summary: "&mut and the golden rule: one writer or many readers."
zone: 2
order: 7
xp: 70
exercises: [mut-ref-quiz, mut-ref-fill, mut-ref-level-up]
---

For a function to be able to **change** a borrowed value, use a mutable reference: `&mut`.

```rust
fn add_power(text: &mut String) {
    text.push_str("!!!");
}

fn main() {
    let mut spell = String::from("Fireball");
    add_power(&mut spell);
    println!("{spell}");
}
```

It takes three `mut`s: the variable (`let mut spell`), the borrow (`&mut spell`) and the parameter type (`&mut String`).

## Changing a borrowed number

With a borrowed number, to read or write the value the reference points to you use `*` (*dereference*):

```rust
fn take_damage(hp: &mut i32, damage: i32) {
    *hp -= damage;
}

fn main() {
    let mut hp = 100;
    take_damage(&mut hp, 30);
    println!("You have {hp} hit points left");
}
```

`*hp -= damage` means "subtract `damage` from the value `hp` points to". With methods like `push_str` you do not need `*`: Rust adds it for you.

## The golden rule of borrowing

At any moment you can have **one** of these two things, never both:

- **many** read-only references (`&`), or
- **a single** mutable reference (`&mut`).

Two `&mut` at once do not compile:

```rust compile_fail=E0499
fn main() {
    let mut name = String::from("Ferris");
    let a = &mut name;
    let b = &mut name;
    a.push('!');
    b.push('?');
}
```

Nor does reading while someone writes:

```rust compile_fail=E0502
fn main() {
    let mut name = String::from("Ferris");
    let reader = &name;
    let writer = &mut name;
    writer.push('!');
    println!("{reader}");
}
```

Why so strict? If someone could change a value while someone else reads it, the reader could see half-changed data, or point to memory that has already moved. This bug is called a **data race** and in other languages it is one of the hardest to find. Rust prevents it at compile time.

## A borrow lasts until its last use

A borrow does not last until the `}`, but until the **last time it is used**. This code does compile, because `reader` is no longer used when `writer` starts:

```rust
fn main() {
    let mut name = String::from("Ferris");
    let reader = &name;
    println!("Reading: {reader}");
    let writer = &mut name;
    writer.push('!');
    println!("Now: {name}");
}
```

## Mission

A question, a gap and a function that levels up your character through a mutable reference.
