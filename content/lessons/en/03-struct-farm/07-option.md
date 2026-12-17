---
title: "Option"
summary: "A value that may or may not be there, without null."
zone: 3
order: 7
xp: 70
exercises: [option-quiz, option-fill-some, option-find-animal]
---

Many languages have a special value, `null`, meaning "there is nothing here". Its inventor called it "the billion-dollar mistake": any variable could be `null`, and if you forget to check, the program crashes.

Rust **has no null**. Instead, the standard library brings an enum:

```rust
pub enum Option<T> {
    None,
    Some(T),
}
```

- `Some(value)`: there is a value.
- `None`: there is nothing.

The `<T>` means "of any type": `Option<u32>` is "maybe a `u32`", `Option<String>` is "maybe a `String`". (You will see this in depth with generics.) `Option`, `Some` and `None` are always available, without writing `Option::`.

```rust
fn find_carrots(day: u32) -> Option<u32> {
    if day % 2 == 0 {
        Some(day * 3)
    } else {
        None
    }
}

fn main() {
    println!("{:?}", find_carrots(4));
    println!("{:?}", find_carrots(5));
}
```

## You cannot use it as if it were the value

An `Option<u32>` **is not** a `u32`. The compiler does not let you add to it directly, so you cannot forget the `None` case:

```rust compile_fail=E0369
fn main() {
    let eggs: Option<u32> = Some(4);
    let total = eggs + 2;
    println!("{total}");
}
```

## Getting the value with `match`

The complete way is a `match`, which forces you to decide what to do in both cases:

```rust
fn describe(eggs: Option<u32>) -> String {
    match eggs {
        Some(n) => format!("There are {n} eggs"),
        None => String::from("The nest is empty"),
    }
}

fn main() {
    println!("{}", describe(Some(6)));
    println!("{}", describe(None));
}
```

## Useful methods

`Option` comes with many methods so you do not have to write a `match` every time:

```rust
fn main() {
    let some: Option<u32> = Some(5);
    let none: Option<u32> = None;

    println!("{}", some.is_some()); // true
    println!("{}", none.is_none()); // true
    println!("{}", some.unwrap_or(0)); // 5
    println!("{}", none.unwrap_or(0)); // 0
    println!("{:?}", some.map(|n| n * 2)); // Some(10)
}
```

- `unwrap_or(x)` gives the value inside, or `x` if it is `None`.
- `map(|n| ...)` transforms the value inside if there is one and leaves `None` as it is. What goes between the `|` is a *closure*, a small function without a name; you will see them in the Functional River.

There is also `unwrap()`, which takes the value out or **stops the program with a panic** if it is `None`:

```rust should_panic
fn main() {
    let none: Option<u32> = None;
    println!("{}", none.unwrap());
}
```

Only use it when you are sure there is a value, or in quick tests.

## Mission

One question, one gap and an animal search that may find nothing.
