---
title: "The three ownership rules"
summary: "Each value has one owner, only one, and is dropped when its owner goes out of scope."
zone: 2
order: 3
xp: 50
exercises: [owner-rules-quiz, scope-quiz, scope-fix]
---

The whole ownership system comes down to **three rules**. Learn them by heart: the rest of the zone follows from them.

1. Each value in Rust has an **owner**: the variable that holds it.
2. A value can only have **one owner at a time**.
3. When the owner goes out of its **scope**, the value is dropped.

## Scope

The **scope** of a variable is the part of the code where it is valid. It starts where you declare it with `let` and ends at the `}` that closes its block.

```rust
fn main() {
    let coins = 10; // coins is valid from here
    {
        let gem = String::from("ruby"); // gem is valid from here
        println!("I have {coins} coins and a {gem}");
    } // gem's scope ends here: the String is freed
    println!("I still have {coins} coins");
} // coins' scope ends here
```

If you try to use a variable outside its scope, the compiler cannot find it:

```rust compile_fail=E0425
fn main() {
    {
        let gem = String::from("ruby");
        println!("{gem}");
    }
    println!("{gem}");
}
```

The error says `cannot find value gem in this scope`.

## Drop: memory is freed on its own

When `gem` goes out of scope, Rust automatically calls a special function, `drop`, which gives back to the system the heap memory where the letters of `"ruby"` were.

You do not have to do anything: no freeing by hand as in C, no waiting for a garbage collector. Because each value has **a single owner**, Rust knows exactly when to free it: when that owner disappears. Not before (it would still be in use) and not after (it would be wasted memory).

## Mission

Two questions and a piece of code that does not compile because a variable lives too short a time.
