---
title: "Fn, FnMut, FnOnce and move"
summary: "Taking and returning closures, and how they capture what they use."
zone: 7
order: 2
xp: 70
exercises: [fntrait-quiz, fntrait-fill, fntrait-tools]
---

If a closure can be kept in a variable, it can also be passed to a function or returned from one. To write those signatures you need to know what type a closure has. Short answer: each closure has its own nameless type, but they all implement one of these three traits.

## The three traits

Depending on what it does with what it captures, a closure implements:

- **`Fn`**: only reads what it captured. It can be called as many times as you like, even from several places at once.
- **`FnMut`**: modifies what it captured. It can be called many times, but needs exclusive access (that is why the variable was `mut`).
- **`FnOnce`**: consumes what it captured (moves it out). It can only be called **once**.

Every `Fn` closure works where an `FnMut` is asked for, and every `FnMut` works where an `FnOnce` is asked for. Rust picks on its own the most flexible trait your code allows.

## Taking closures

They are used as trait bounds, in the form `Fn(parameters) -> return`:

```rust
fn apply<F: Fn(u32) -> u32>(f: F, x: u32) -> u32 {
    f(x)
}

fn repeat<F: FnMut()>(times: u32, mut f: F) {
    for _ in 0..times {
        f();
    }
}

fn main() {
    let bonus = 3;
    println!("{}", apply(|x| x + bonus, 10)); // 13

    let mut splashes = 0;
    repeat(4, || splashes += 1);
    println!("{splashes} splashes"); // 4 splashes
}
```

In `repeat` the parameter is `mut f`, because calling an `FnMut` changes it. The short form `f: impl Fn(u32) -> u32` works too.

A normal function also fits where a closure is asked for, if the signature matches:

```rust
fn double(x: u32) -> u32 {
    x * 2
}

fn main() {
    let doubled: Vec<u32> = [1, 2, 3].into_iter().map(double).collect();
    println!("{doubled:?}"); // [2, 4, 6]
}
```

## `FnOnce`: only once

```rust
fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    let message = String::from("the bridge is broken");
    let deliver = || message;
    println!("{}", run_once(deliver));
}
```

`deliver` returns `message`, that is, it **moves** it out. Afterwards it no longer has it, so it could not be called again. That is why it only implements `FnOnce`.

## `move`: capturing by value

By default, a closure captures in the lightest way possible: if it only reads, it borrows. `move` forces it to keep what it captures (move or copy it inside). It is essential when the closure will live longer than the variables it uses, for example when returning it:

```rust compile_fail=E0373
fn make_adder(n: u32) -> impl Fn(u32) -> u32 {
    |x| x + n
}

fn main() {
    println!("{}", make_adder(5)(10));
}
```

`n` disappears when `make_adder` ends, but the returned closure still needs it. The compiler suggests exactly the fix:

```rust
fn make_adder(n: u32) -> impl Fn(u32) -> u32 {
    move |x| x + n
}

fn main() {
    let add_five = make_adder(5);
    println!("{}", add_five(10)); // 15
    println!("{}", make_adder(1)(1)); // 2
}
```

With `move`, the closure keeps its own copy of `n`. Look at the return type: `impl Fn(u32) -> u32`, "something that can be called with a `u32` and gives a `u32`". You will see a lot more of it with the threads of the Concurrency Castle, where `move` is everyday bread.

## Mission

One question, one gap and a toolbox that builds functions.
