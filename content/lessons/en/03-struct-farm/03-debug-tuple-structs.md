---
title: "Debug and tuple structs"
summary: "Printing a struct with {:?}, derive, and structs without field names."
zone: 3
order: 3
xp: 50
exercises: [debug-quiz, debug-fill-derive, tuple-struct-area]
---

If you try to print a whole struct with `{}`, it does not compile: Rust does not know how you want it shown.

```rust compile_fail=E0277
struct Cow {
    name: String,
    milk: u32,
}

fn main() {
    let cow = Cow { name: String::from("Lola"), milk: 8 };
    println!("{cow}");
}
```

## `#[derive(Debug)]` and `{:?}`

For debugging there is a format meant for programmers, `{:?}`. A struct can use it if you ask with `#[derive(Debug)]` above its definition:

```rust
#[derive(Debug)]
struct Cow {
    name: String,
    milk: u32,
}

fn main() {
    let cow = Cow { name: String::from("Lola"), milk: 8 };
    println!("{cow:?}");
    println!("{cow:#?}");
    println!("{} gives {} litres", cow.name, cow.milk);
}
```

The first line prints `Cow { name: "Lola", milk: 8 }`. With `{:#?}` you get the same but over several lines, easier to read for big structs.

`derive` asks the compiler to **write the code for you**. `Debug` is one of the *traits* that can be derived; in the Trait Tower you will see what a trait really is. For now, two more useful ones:

- `Clone`: lets you call `.clone()` on your struct.
- `PartialEq`: lets you compare two instances with `==`.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Cow {
    name: String,
    milk: u32,
}

fn main() {
    let lola = Cow { name: String::from("Lola"), milk: 8 };
    let copy = lola.clone();
    println!("Equal? {}", lola == copy);
}
```

## Tuple structs

Sometimes the fields do not need names. A **tuple struct** is like a tuple with a name of its own:

```rust
#[derive(Debug)]
struct Point(i32, i32);

struct Meters(u32);

fn main() {
    let gate = Point(3, 7);
    let fence = Meters(40);
    println!("Gate at x={}, y={}", gate.0, gate.1);
    println!("{gate:?}");
    println!("Fence of {} metres", fence.0);
}
```

What is `Meters(u32)` good for if `u32` already exists? So the compiler **does not mix them up**. A function that asks for `Meters` does not accept a loose `u32` that might have been litres:

```rust compile_fail=E0308
struct Meters(u32);

fn fence_cost(length: Meters) -> u32 {
    length.0 * 2
}

fn main() {
    let liters: u32 = 40;
    println!("{}", fence_cost(liters));
}
```

This trick is called a *newtype*, and you will see it a lot in Rust.

## Mission

One question, a missing `derive` and a rectangle of land made with a tuple struct.
