---
title: "for loops and ranges"
summary: "Going through ranges and arrays with for."
zone: 1
order: 10
xp: 60
exercises: [for-range-quiz, for-order-sum, for-count-even]
---

`for` is the loop you will use most in Rust. It goes through the elements of something, one by one, and stops by itself.

## Ranges

A **range** is a sequence of numbers:

- `1..4` goes from 1 to 3 (4 is **not** included);
- `1..=4` goes from 1 to 4 (with `=`, it is included).

```rust
fn main() {
    for n in 1..=3 {
        println!("Round {n}");
    }
}
```

To count backwards, add `.rev()` (for *reverse*):

```rust
fn main() {
    for n in (1..=3).rev() {
        println!("{n}...");
    }
    println!("Liftoff!");
}
```

## Going through an array

With `for` you can visit every element of an array without worrying about indexes:

```rust
fn main() {
    let loot = [5, 12, 3];
    let mut total = 0;
    for coins in loot {
        total += coins;
    }
    println!("Total loot: {total}");
}
```

This way you cannot step outside the array by mistake. With an index you can, and Rust stops the program with a **panic** so it never reads memory that is not yours:

```rust should_panic
fn main() {
    let loot = [5, 12, 3];
    let i = loot.len(); // 3: one position past the end
    println!("{}", loot[i]);
}
```

The message is `index out of bounds: the len is 3 but the index is 3`.

## Which one do I use?

- `for`: when you know what to go through (a range, an array). The most common one.
- `while`: when you repeat as long as a condition holds.
- `loop`: when you do not know when you will stop, or want to return a value with `break`.

## Mission

Complete the challenges. Then the village boss awaits.
