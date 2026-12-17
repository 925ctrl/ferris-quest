---
title: "Hello, world!"
summary: "Your first Rust program and the println! macro."
zone: 1
order: 3
xp: 50
exercises: [hello-macro-quiz, hello-fill-main, hello-order-main, hello-greet]
---

Every Rust program you can run starts in a function called `main`. When you run it, Rust finds `main` and runs what is inside, line by line.

```rust
fn main() {
    println!("Hello, world!");
}
```

- `fn` means "function".
- `println!` prints some text and a line break. The `!` tells you it is a **macro** (a special Rust tool), not a normal function.
- Every statement ends with `;`.

## Common mistake: forgetting the `!`

If you write `println` without `!`, Rust looks for a *function* with that name, cannot find it, and tells you:

```rust compile_fail=E0423
fn main() {
    println("Hello, world!");
}
```

The compiler says `cannot find function println` and suggests: *use `!` to invoke the macro*.

## Mission

Put what you learned to the test with the challenges below. The last one is real code: it runs in the Rust Playground, and the quest completes when every goal passes.
