---
title: "rustfmt and clippy"
summary: "Automatic formatting with cargo fmt and style advice with cargo clippy."
zone: 8
order: 9
xp: 70
exercises: [clippy-quiz, clippy-fill, clippy-tidy]
---

The compiler checks that your code is **correct**. But more things make code good: that it has the usual formatting, that it uses the idiomatic forms and that it does no extra work. For that, Rust ships two helpers: **rustfmt** and **clippy**.

## rustfmt: formatting is not up for debate

```sh
cargo fmt
```

It rewrites every file in the project with Rust's **official formatting**: 4-space indentation, where braces go, when to break a long line, the order of `use` lines... It does not change what the code does, only how it looks.

The big advantage is that nobody argues about style: all the Rust code in the world looks similar, and yours too. Many editors run it on their own when saving. In a team project it is usually checked in CI:

```sh
cargo fmt --check    # fails if any file does not have the official formatting
```

## clippy: a reviewer that never gets tired

```sh
cargo clippy
```

Clippy is a set of hundreds of **lints**: checks that look for common mistakes, unidiomatic or slow code. It does not replace the compiler; it runs after it and gives you advice with an explanation and, almost always, with the fix.

Look at this function. It compiles and works:

```rust
pub fn average(scores: &Vec<u32>) -> Option<f64> {
    if scores.len() == 0 {
        return None;
    }
    let mut total = 0;
    for i in 0..scores.len() {
        total = total + scores[i];
    }
    return Some(total as f64 / scores.len() as f64);
}
```

But clippy has several things to say:

| Lint | What it says |
| --- | --- |
| `ptr_arg` | `&Vec<u32>` as a parameter forces you to have a `Vec`; `&[u32]` also accepts arrays and slices. |
| `len_zero` | `scores.len() == 0` is said `scores.is_empty()`. |
| `needless_range_loop` | Walking indexes to read `scores[i]` is clearer as `for score in scores`. |
| `assign_op_pattern` | `total = total + x` is written `total += x`. |
| `needless_return` | The `return` on the last line is unnecessary: the last expression is already what gets returned. |

With all the advice applied, and using what you already know about iterators:

```rust
pub fn average(scores: &[u32]) -> Option<f64> {
    if scores.is_empty() {
        return None;
    }
    let total: u32 = scores.iter().sum();
    Some(f64::from(total) / scores.len() as f64)
}
```

Shorter, clearer and more useful: now it can be called with `average(&[7, 9])` without creating a `Vec`.

The same goes for `&String`: as a parameter, `&str` is better, because it accepts both `&String` and a literal `"hello"`.

Some of clippy's advice applies itself:

```sh
cargo clippy --fix
```

## Silencing a lint (with a reason)

Sometimes you know what you are doing and the advice does not apply. You can turn a lint off for one specific item with an attribute:

```rust
#[allow(clippy::too_many_arguments)]
pub fn spawn_monster(x: i32, y: i32, hp: u32, speed: u32, attack: u32, defense: u32, level: u32, boss: bool) -> String {
    format!("({x},{y}) hp={hp} spd={speed} atk={attack} def={defense} lvl={level} boss={boss}")
}
```

Even better is `#[expect(...)]`: it works the same, but if one day the warning goes away (because you changed the code), the compiler tells you it is no longer needed. That way forgotten `allow`s do not pile up.

The compiler's own warnings work the same way: `#[allow(dead_code)]`, `#[expect(unused_variables)]`... In this course all the code is compiled with `-D warnings`, which turns any warning into an error. Many projects do the same in CI with clippy:

```sh
cargo clippy -- -D warnings
```

## A workshop routine

Before calling a change done:

```sh
cargo fmt
cargo clippy
cargo test
```

Formatting, advice and tests. If all three are clean, the code is ready for someone else to read.

## Mission

A question, some gaps with the idiomatic forms and some old code to tidy up until it passes its tests.
