---
title: "Dangling references"
summary: "Why Rust will not let you return a reference to something that dies."
zone: 2
order: 8
xp: 60
exercises: [dangling-quiz, dangling-fix]
---

A **dangling reference** points to memory that has already been freed. In C it is a classic bug: the program reads garbage, or worse. In Rust it **does not compile**.

## The attempt

This function creates a `String` and returns a reference to it:

```rust compile_fail=E0106
fn make_banner() -> &String {
    let banner = String::from("Welcome!");
    &banner
}

fn main() {
    let b = make_banner();
    println!("{b}");
}
```

Think about what would happen: `banner` owns the text. When `make_banner` ends, `banner` goes out of scope and the text is freed. The returned reference would point to memory that no longer exists.

The compiler catches it. The message talks about a *lifetime*: `missing lifetime specifier`. Lifetimes are how Rust tracks how long each borrow lives; you will study them in depth in the Trait Tower. For now the idea is enough: **a reference can never outlive the value it points to**.

## The fix: return the value

If the function creates the value, it should return the value, not a reference. That way ownership passes to the caller and nothing is freed too early:

```rust
fn make_banner() -> String {
    String::from("Welcome!")
}

fn main() {
    let b = make_banner();
    println!("{b}");
}
```

## What if the function receives a reference?

Then it can return a reference, as long as it points to what it received, because that lives outside the function:

```rust
fn same_text(text: &str) -> &str {
    text
}

fn main() {
    let name = String::from("Ferris");
    let r = same_text(&name);
    println!("{r}");
}
```

What it can never do is return a reference to a **local** variable, created inside the function itself:

```rust compile_fail=E0515
fn with_title(name: &str) -> &str {
    let titled = format!("Sir {name}");
    &titled
}

fn main() {
    println!("{}", with_title("Ferris"));
}
```

`cannot return reference to local variable titled`.

## Mission

A question and a function that tries to return a dangling reference.
