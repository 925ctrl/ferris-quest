---
title: "Unit tests"
summary: "Writing your own tests with #[test], assert_eq!, should_panic and tests that return Result."
zone: 8
order: 6
xp: 70
exercises: [test-quiz, test-fill, test-split]
---

Every code challenge in this course comes with tests: functions that check your solution and that you see as mission goals. Now it is your turn on the other side: writing your own. A test is simply a function that **panics if something is wrong**. If it finishes without panicking, the test passes.

## The tests module

The Rust habit is to put unit tests in the same file as the code, in a `tests` module at the end:

```rust
pub fn add_xp(current: u32, gained: u32) -> u32 {
    current.saturating_add(gained)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_xp() {
        assert_eq!(add_xp(10, 5), 15);
    }

    #[test]
    fn never_overflows() {
        assert_eq!(add_xp(u32::MAX, 1), u32::MAX);
    }
}
```

Piece by piece:

- `#[cfg(test)]` says: "compile this module **only** when running the tests". In `cargo build` it does not exist, so it does not bloat your program.
- `use super::*;` brings in the whole parent module, the one with the code under test. Since `tests` is a child, it also sees private functions: in Rust they can be tested directly.
- `#[test]` marks each test function. Cargo finds them all and runs them.

They are run with `cargo test`:

```text
running 2 tests
test tests::adds_xp ... ok
test tests::never_overflows ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## The checking macros

| Macro | Panics if... |
| --- | --- |
| `assert!(cond)` | `cond` is `false`. |
| `assert_eq!(a, b)` | `a != b`. It shows both values. |
| `assert_ne!(a, b)` | `a == b`. |

All three accept a message of your own at the end, in the same format as `println!`, to explain what went wrong:

```rust
fn main() {
    let level = 3;
    let names = ["Ana", "Leo"];
    assert!(level > 0, "the level should be positive, it is {level}");
    assert_eq!(names.len(), 2, "players are missing: {names:?}");
    assert_ne!(names[0], names[1]);
    println!("all good");
}
```

As you can see, they can also be used outside tests: an `assert!` in normal code checks something that **must** be true and stops the program if it is not.

To use `assert_eq!` with your own types, they must implement `PartialEq` (to compare) and `Debug` (to show them if they fail). The usual way is to derive them: `#[derive(Debug, PartialEq)]`.

## Testing that something panics

Sometimes the right thing **is** the panic, for example when receiving impossible data. With `#[should_panic]` the test passes only if there is a panic. Adding `expected`, the message must also contain that text, so a panic for some other reason is not accepted:

```rust
pub fn share(coins: u32, crew: u32) -> u32 {
    if crew == 0 {
        panic!("no crew to share with");
    }
    coins / crew
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_evenly() {
        assert_eq!(share(10, 3), 3);
    }

    #[test]
    #[should_panic(expected = "no crew")]
    fn empty_crew_panics() {
        share(10, 0);
    }
}
```

## Tests that return `Result`

A test can also return `Result<(), E>`: it passes if it gives `Ok(())` and fails if it gives `Err`. That way you can use `?` inside, very handy when what you are testing returns `Result`:

```rust
pub fn parse_level(text: &str) -> Result<u32, String> {
    text.trim().parse().map_err(|_| format!("invalid level: {text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_levels() -> Result<(), String> {
        let level = parse_level(" 7 ")?;
        assert_eq!(level, 7);
        Ok(())
    }
}
```

## Choosing which tests to run

```sh
cargo test                  # all of them
cargo test share            # only those with "share" in their name
cargo test -- --ignored     # only those marked with #[ignore]
cargo test -- --nocapture   # shows the println! of passing tests
```

`#[ignore]`, placed under `#[test]`, sets aside a test that is very slow: it does not run unless you ask for it.

## What to test?

A good test checks **one** thing and its name says it (`never_overflows`, `empty_crew_panics`). Test the normal cases, but above all the edges: the empty list, zero, the maximum, text with spaces. That is where bugs hide.

## Mission

A question, some checks to complete and a loot split with its tests, including the panic one.
