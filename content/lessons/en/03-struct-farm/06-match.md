---
title: "match in depth"
summary: "Every case covered, the _ wildcard and several patterns per arm."
zone: 3
order: 6
xp: 60
exercises: [match-quiz, match-fill-wildcard, match-egg-grade]
---

`match` compares a value against a list of **patterns**, top to bottom, and runs the first arm that fits. It is like a much more expressive `if`/`else if`, and it is also an **expression**: it returns a value.

```rust
enum Coin {
    Copper,
    Silver,
    Gold,
}

fn value(coin: Coin) -> u32 {
    match coin {
        Coin::Copper => 1,
        Coin::Silver => 10,
        Coin::Gold => {
            println!("A gold coin!");
            100
        }
    }
}

fn main() {
    let total = value(Coin::Copper) + value(Coin::Silver) + value(Coin::Gold);
    println!("Total: {total}");
}
```

If an arm needs several lines, use braces; its value is the last expression, without `;`.

## Every case must be covered

`match` is **exhaustive**: the compiler checks that you cover every possibility. If you leave a variant out, it does not compile:

```rust compile_fail=E0004
enum Coin {
    Copper,
    Silver,
    Gold,
}

fn value(coin: Coin) -> u32 {
    match coin {
        Coin::Copper => 1,
        Coin::Silver => 10,
    }
}

fn main() {
    println!("{}", value(Coin::Gold));
}
```

This is a big help: if tomorrow you add a `Coin::Diamond` variant, the compiler points at **every** `match` you need to update.

## The `_` wildcard

For numbers or texts you cannot list every value. The `_` pattern matches **anything** and goes last, like an "otherwise":

```rust
fn day_name(day: u32) -> &'static str {
    match day {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        _ => "another day",
    }
}

fn main() {
    println!("{}", day_name(2));
    println!("{}", day_name(9));
}
```

(`&'static str` is a text that lives for the whole program, like texts in quotes. You will understand it properly with *lifetimes*; for now, read it as "a fixed text".)

## Several patterns and ranges

An arm can accept several patterns separated by `|`, or a range with `..=`:

```rust
fn describe(eggs: u32) -> &'static str {
    match eggs {
        0 => "none",
        1 | 2 => "a few",
        3..=11 => "quite a lot",
        _ => "a dozen or more!",
    }
}

fn main() {
    for eggs in [0, 2, 7, 15] {
        println!("{eggs}: {}", describe(eggs));
    }
}
```

## Extra conditions: `if` in an arm

After a pattern you can add `if condition` (a *match guard*). The arm is only chosen if the pattern fits **and** the condition is true:

```rust
fn weather(temp: i32) -> &'static str {
    match temp {
        t if t < 0 => "frost",
        t if t > 30 => "heat",
        _ => "mild",
    }
}

fn main() {
    println!("{}", weather(-5));
    println!("{}", weather(20));
}
```

The `t` pattern matches any number and gives it the name `t` to use in the condition.

## Mission

One question, a missing wildcard and an egg grader by weight.
