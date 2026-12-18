---
title: "Closures"
summary: "Nameless functions you can keep in variables that capture their surroundings."
zone: 7
order: 1
xp: 60
exercises: [clos-quiz, clos-fill, clos-catch]
---

Welcome to the Functional River. Here the water flows from place to place changing along the way, just like data in a chain of iterators. And the piece that turns the river's mills is the **closure**.

You already used them at the Market: `map(|n| n * 2)`, `filter(|&p| p > 3)`. Now it is time to understand them in depth.

## A function that fits in a variable

A closure is a function without a name. It is written with its parameters between vertical bars, and it can be kept in a variable and called later:

```rust
fn main() {
    let double = |x: u32| x * 2;
    let add = |a: u32, b: u32| -> u32 { a + b };
    let greet = || println!("Hello from the river!");

    println!("{}", double(4)); // 8
    println!("{}", add(2, 3)); // 5
    greet();
}
```

- `|x: u32| x * 2`: one parameter and a single expression, no braces.
- `|a: u32, b: u32| -> u32 { a + b }`: the full form, with types and braces.
- `|| ...`: no parameters.

## Inferred types (only once)

You usually do not need to write the types: Rust works them out from how you use it. But once worked out, they stay fixed:

```rust compile_fail=E0308
fn main() {
    let echo = |x| x;
    let a = echo(String::from("croak"));
    let b = echo(5);
    println!("{a} {b}");
}
```

The first call fixes `x` as a `String`, so the second one, with a number, does not fit. A closure is not generic: it has **one** concrete type for each parameter.

## What makes them special: they capture their surroundings

A normal function (`fn`) only sees its parameters. A closure can use the variables around it:

```rust
fn main() {
    let limit = 10;
    let too_big = |x: u32| x > limit;
    println!("{} {}", too_big(12), too_big(3)); // true false
}
```

`too_big` uses `limit` without receiving it as a parameter: it **captures** it. With an `fn` you cannot:

```rust compile_fail=E0434
fn main() {
    let limit = 10;
    fn too_big(x: u32) -> bool {
        x > limit
    }
    println!("{}", too_big(12));
}
```

That is why closures fit iterators so well: the filter can depend on something only known at run time.

```rust
fn main() {
    let catches = vec![3, 12, 7, 15, 1];
    let limit = 5;
    let big = catches.iter().filter(|&&c| c > limit).count();
    println!("{big} big fish"); // 3 big fish
}
```

## Capturing to change

A closure can also **modify** what it captures. Then the closure's variable has to be `mut`, because calling it changes something:

```rust
fn main() {
    let mut fish = 0;
    let mut catch = |n: u32| fish += n;
    catch(2);
    catch(3);
    println!("{fish} fish"); // 5 fish
}
```

While `catch` can still be used, it holds a mutable borrow of `fish`, and the borrowing rules still apply: you could not print `fish` between two calls to `catch`. After the last call, the borrow ends and `fish` is free again.

A closure that changes what it captured also works inside a `map`, for example to keep a running total:

```rust
fn main() {
    let mut total = 0;
    let running: Vec<u32> = [2, 5, 1]
        .iter()
        .map(|x| {
            total += x;
            total
        })
        .collect();
    println!("{running:?}"); // [2, 7, 8]
}
```

## Mission

One question, one gap and the river's fishing log.
