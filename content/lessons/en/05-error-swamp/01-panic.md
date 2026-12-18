---
title: "panic!, unwrap and expect"
summary: "Errors that stop the program and when it is fine to use them."
zone: 5
order: 1
xp: 60
exercises: [panic-quiz, panic-fill-expect, panic-share]
---

Welcome to the Error Swamp. Here the ground sinks with every step, so you are going to learn to walk carefully: what to do when something goes wrong.

Rust splits errors into two groups:

- **Unrecoverable**: a failure that should never happen, a bug. The only sensible thing is to stop the program. That is what `panic!` is for.
- **Recoverable**: something that can fail in a normal way, such as reading a number the user typed wrong. That is what `Result` is for, which you already know from the Struct Farm.

## `panic!`

`panic!` stops the program right away and shows a message:

```rust should_panic
fn main() {
    let depth = 120;
    if depth > 100 {
        panic!("The swamp is too deep: {depth} meters!");
    }
    println!("This is never printed");
}
```

When you run it you will see something like this:

```text
thread 'main' panicked at src/main.rs:4:9:
The swamp is too deep: 120 meters!
```

Just like `println!`, it accepts `{}` to put values in the message. Rust also panics on its own when you do something impossible, such as reading `v[10]` in a vector with 3 elements.

## `unwrap`: "there is surely something"

You already saw `unwrap()` with `Option`: if there is `Some(value)`, it gives you the value; if there is `None`, it panics. With `Result` it does the same: it gives you what is inside `Ok`, and if it is `Err` it panics.

```rust
fn main() {
    let steps: u32 = "12".parse().unwrap();
    println!("{steps} steps");
}
```

It works because `"12"` is a number. But if the text were `"twelve"`:

```rust should_panic
fn main() {
    let steps: u32 = "twelve".parse().unwrap();
    println!("{steps} steps");
}
```

The panic message is not very helpful: `called Result::unwrap() on an Err value: ParseIntError { kind: InvalidDigit }`. Which number? Where?

## `expect`: unwrap with an explanation

`expect("message")` does the same as `unwrap`, but if it fails it shows **your** message. Use it to explain why you believe it cannot fail:

```rust
fn main() {
    let lanterns = vec![3, 1, 4];
    let first = lanterns.first().expect("the list of lanterns is never empty");
    let max_depth: u32 = "40".parse().expect("40 is a fixed number");
    println!("{first} {max_depth}");
}
```

If one day someone leaves the list empty, the message will say exactly which assumption broke.

## When is it worth it?

`unwrap` and `expect` are shortcuts. They are fine:

- In examples, tests and quick programs.
- When you **know** it cannot fail, such as reading `"40"` written in your own code. Then use `expect` and leave the reason written down.

In every other case, especially with data that comes from outside (a user, a file, the network), return an `Option` or a `Result` and let the caller decide. This swamp is all about that.

## Mission

One question, one gap and a function that shares coins without falling into the mud.
