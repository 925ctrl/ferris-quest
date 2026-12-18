---
title: "Integration tests"
summary: "The tests/ folder, testing only the public part and reading what cargo test reports."
zone: 8
order: 7
xp: 70
exercises: [integ-quiz, integ-common-quiz, test-report]
---

Unit tests live next to the code and test single pieces, even private ones. But you also want to know whether your library works **the way someone else will use it**: only through what is public, combining several pieces. That is what **integration tests** are for.

## The `tests/` folder

Integration tests go in a `tests/` folder, next to `src/`:

```text
smithy/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    ├── forging.rs
    └── repairs.rs
```

Cargo treats **each file** in `tests/` as a separate crate, which uses your library just like a stranger would: with `use smithy::...` at the top and seeing only what is `pub`. There is no need for `#[cfg(test)]`: Cargo only compiles that folder when running `cargo test`.

We can imitate it in a single file. Imagine the `smithy` module is your library and the `forging` module is `tests/forging.rs`:

```rust
// This would be src/lib.rs, the `smithy` library.
mod smithy {
    pub fn forge(metal: &str, hits: u32) -> String {
        format!("{metal} {}", quality(hits))
    }

    fn quality(hits: u32) -> &'static str {
        if hits >= 10 { "sword" } else { "knife" }
    }
}

// And this would be tests/forging.rs. There it would start with `use smithy::forge;`.
#[cfg(test)]
mod forging {
    use crate::smithy::forge;

    #[test]
    fn many_hits_make_a_sword() {
        assert_eq!(forge("iron", 12), "iron sword");
    }

    #[test]
    fn few_hits_make_a_knife() {
        assert_eq!(forge("bronze", 3), "bronze knife");
    }
}
```

The difference from unit tests is exactly what they **cannot** do: from `tests/forging.rs` there is no way to call `quality`, which is private. It is tested through `forge`, as any user would.

## Only for libraries

Integration tests use your **library**. If your package only has `src/main.rs`, there is nothing to import from `tests/`. It is one more reason for the pattern from the crates lesson: the logic in `src/lib.rs` and a short `main.rs` that calls it.

## Code shared between tests

If several test files need the same helper (creating test data, for example), put it in `tests/common/mod.rs`:

```text
tests/
├── common/
│   └── mod.rs      ← pub fn sample_metals() ...
├── forging.rs      ← mod common;  and then common::sample_metals()
└── repairs.rs      ← mod common;
```

Why `common/mod.rs` and not `common.rs`? Because Cargo treats every `.rs` directly inside `tests/` as a test crate, and `common.rs` would show up in the output as an empty test file. Inside a subfolder, it does not.

## Reading the output of `cargo test`

`cargo test` runs three batches: the unit tests, those of each file in `tests/` and those in the documentation (you will see them in the next lesson). When something fails, the output says what and why:

```text
running 3 tests
test tests::shares_evenly ... ok
test tests::empty_crew_panics ... ok
test tests::reads_levels ... FAILED

failures:

---- tests::reads_levels stdout ----
thread 'tests::reads_levels' panicked at src/lib.rs:21:9:
assertion `left == right` failed
  left: 8
 right: 7

failures:
    tests::reads_levels

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

Look at `left` and `right`: they are the two values of `assert_eq!`, in the order you wrote them. That is why it pays to always put the computed value first and the expected one second, so you can read the failure without thinking.

## Unit or integration

- **Unit**: many, small and fast. They test each function from the inside, private ones included.
- **Integration**: fewer, bigger. They test that the pieces fit together, using only what is public.

A healthy project has both.

## Mission

Two questions and a reader for the output of `cargo test`, which sums up how many tests passed, failed or were ignored.
