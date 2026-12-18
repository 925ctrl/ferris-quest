---
title: "panic or Result?"
summary: "When to stop the program, when to return an error, and types that are always valid."
zone: 5
order: 9
xp: 70
exercises: [when-quiz, when-fill, when-health]
---

You already have every tool. The important question is left: when something goes wrong, do you panic or return a `Result`?

## The rule

- **`Result`** when the failure is **expected**: the user types a number wrong, a line is missing from a file, there is no stock left. The caller can do something: warn, ask again, use a default value.
- **panic** when the failure is a **bug**: something that, if the program were written correctly, could not happen. Going on would be worse than stopping.

One example of each:

```rust
fn parse_age(text: &str) -> Result<u32, String> {
    text.trim()
        .parse()
        .map_err(|_| format!("'{text}' is not an age"))
}

fn average(total: u32, count: u32) -> u32 {
    assert!(count > 0, "average needs at least one element");
    total / count
}

fn main() {
    println!("{:?}", parse_age("thirty")); // the user made a mistake: Result
    println!("{}", average(90, 3)); // calling it with 0 would be a bug: panic
}
```

## `assert!` and `unreachable!`

`assert!(condition, "message")` panics if the condition is false. It is used to write down, and check, something you believe always holds:

```rust should_panic
fn average(total: u32, count: u32) -> u32 {
    assert!(count > 0, "average needs at least one element");
    total / count
}

fn main() {
    let empty: Vec<u32> = Vec::new();
    let total: u32 = empty.iter().sum();
    println!("{}", average(total, empty.len() as u32));
}
```

You already know its cousin `assert_eq!` from tests. `unreachable!()` is for a `match` arm that should never run:

```rust
fn parity(n: u32) -> &'static str {
    match n % 2 {
        0 => "even",
        1 => "odd",
        _ => unreachable!("n % 2 can only be 0 or 1"),
    }
}

fn main() {
    println!("{} {}", parity(4), parity(7));
}
```

The compiler does not know that `n % 2` can only be 0 or 1, so it makes you cover the rest with `_`. `unreachable!` says "this never happens; if it does, it is a bug". (The `&'static str` is a text written in the program itself; you will understand it in the Trait Tower.)

## Types that are always valid

A very Rust idea: instead of checking the data in every function, check it **once**, when the value is created. If `new` returns a `Result`, every value that exists has already passed the check:

```rust
#[derive(Debug)]
struct Potion {
    dose: u32,
}

impl Potion {
    fn new(dose: u32) -> Result<Potion, String> {
        if dose == 0 || dose > 10 {
            return Err(format!("invalid dose: {dose} (it must be between 1 and 10)"));
        }
        Ok(Potion { dose })
    }

    fn half(&self) -> u32 {
        // No need to check anything here: dose is always between 1 and 10.
        self.dose.div_ceil(2)
    }
}

fn main() {
    match Potion::new(7) {
        Ok(p) => println!("half dose: {}", p.half()),
        Err(e) => println!("{e}"),
    }
    println!("{:?}", Potion::new(50).map(|p| p.half()));
}
```

`div_ceil(2)` divides rounding up. Methods such as `half` do not have to be suspicious: the `Result` from `new` already filtered out the bad values. In the Cargo Workshop you will learn to make the field private, so nobody can skip `new` from outside.

## The swamp in a nutshell

- `panic!`, `unwrap`, `expect`, `assert!`: for bugs and for shortcuts where failure is impossible.
- `Result` with `?`: for everything that can fail in a normal way.
- `map_err`, `ok_or`, `From`: to turn an error into the one you need.
- Your own enum with `Display` in libraries; `Box<dyn Error>` in `main` and small programs.

## Mission

One question, two gaps and an adventurer's health bar.
