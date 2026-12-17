---
title: "Decisions with if"
summary: "if, else if, else, comparisons and if as an expression."
zone: 1
order: 8
xp: 60
exercises: [if-bool-quiz, if-fill-else, if-rank]
---

With `if` your program makes decisions: it runs a block only if a condition is true.

```rust
fn main() {
    let hp = 3;
    if hp < 5 {
        println!("Careful, you are low on health!");
    } else {
        println!("You are in good shape.");
    }
}
```

## Comparisons and logic

| Operator | Means |
| --- | --- |
| `==` | equal to (two `=` signs!) |
| `!=` | not equal to |
| `<`, `<=` | less than, less than or equal |
| `>`, `>=` | greater than, greater than or equal |
| `&&` | and (both conditions) |
| `\|\|` | or (at least one) |
| `!` | not (flips `true` and `false`) |

And to know whether a number divides another you use `%`, the **remainder** of the division: `10 % 3` is `1`, and `9 % 3` is `0`.

## Several options: `else if`

```rust
fn main() {
    let gold = 42;
    if gold >= 100 {
        println!("You are rich");
    } else if gold > 0 {
        println!("You have some gold");
    } else {
        println!("Empty pockets");
    }
}
```

Rust tries the conditions in order and runs only the first one that holds.

## The condition must be a `bool`

In other languages `if 1` works. Not in Rust: the condition must be `true` or `false`.

```rust compile_fail=E0308
fn main() {
    let lives = 1;
    if lives {
        println!("Still alive");
    }
}
```

Write the full comparison: `if lives > 0`.

## `if` is an expression too

Since `if` produces a value, you can store it in a variable or return it from a function. Both branches must give the same type:

```rust
fn main() {
    let level = 7;
    let title = if level >= 5 { "veteran" } else { "rookie" };
    println!("You are a {title}");
}
```

## Mission

In the last challenge you assign an adventurer's rank from their score.
