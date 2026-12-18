---
title: "Documentation and doc tests"
summary: "/// and //! comments, the usual sections, examples that run as tests and cargo doc."
zone: 8
order: 8
xp: 70
exercises: [doc-quiz, doc-order, doc-slug]
---

When you open the documentation of `Vec` or `HashMap`, everything you read (the explanations, the examples, the links) came from comments in the code itself. Rust ships with that tool, and your code can have documentation just as good with very little effort.

## Three kinds of comment

- `//` is a normal comment: for whoever reads the code. It does not show up in the documentation.
- `///` documents **what comes below it**: a function, a struct, a field, a variant...
- `//!` documents **what contains it**: it goes at the top of `lib.rs` (for the whole crate) or of a module.

Inside documentation comments you write **Markdown**: `**bold**`, lists, `code`, headings with `#`... And with brackets, like [`Vec`], you create links to other types.

## A well-documented function

```rust
//! Tools from the workshop smithy.

/// Forges a piece with the given metal and number of hits.
///
/// With 10 hits or more you get a sword; with fewer, a knife.
///
/// # Examples
///
/// ```
/// use smithy::forge;
///
/// assert_eq!(forge("iron", 12), Ok(String::from("iron sword")));
/// assert_eq!(forge("bronze", 3), Ok(String::from("bronze knife")));
/// ```
///
/// # Errors
///
/// Gives an error if `hits` is 0: no hits, no piece.
///
/// ```
/// use smithy::forge;
///
/// assert!(forge("gold", 0).is_err());
/// ```
pub fn forge(metal: &str, hits: u32) -> Result<String, String> {
    if hits == 0 {
        return Err(String::from("no hits, no piece"));
    }
    let piece = if hits >= 10 { "sword" } else { "knife" };
    Ok(format!("{metal} {piece}"))
}
```

The habit is to start with **one sentence** that says what it does (it is the one shown in listings) and then give details. And there are sections everyone recognizes:

| Section | What it tells |
| --- | --- |
| `# Examples` | How it is used, with code. The most important one. |
| `# Errors` | When it returns `Err` and why. |
| `# Panics` | When it may panic. |
| `# Safety` | For `unsafe` code (you will see it in the Dungeon). |

Section headings are written in English by convention, even when the text is in another language.

## Doc tests: examples that get checked

Here comes the best part: the code blocks inside the documentation **run as tests** with `cargo test`. Each one is compiled as a small separate program that uses your crate from the outside (that is why they start with `use smithy::forge;`). If the example stops compiling or an `assert_eq!` fails, the test fails.

That way the documentation never lies: if you change `forge` and forget to update the example, `cargo test` warns you. It is the same idea this course uses to check all of its code.

Some lines of the example are necessary but distracting. If they start with `# `, they run but are **not shown** in the documentation:

```rust
/// Adds up the experience from several quests.
///
/// # Examples
///
/// ```
/// # use smithy::total_xp;
/// let xp = total_xp(&[50, 70, 80]);
/// assert_eq!(xp, 200);
/// ```
pub fn total_xp(quests: &[u32]) -> u32 {
    quests.iter().sum()
}
```

The reader sees only the two important lines, and the test still has its `use`.

## `cargo doc`

```sh
cargo doc --open
```

It generates the documentation of your crate **and of all its dependencies** as HTML, and opens it in the browser. It looks the same as the standard library's, search box included. When you publish a crate on crates.io, its documentation shows up on its own at [docs.rs](https://docs.rs).

## What to document?

Everything `pub`: it is what others will use without reading your code inside. Good documentation says **what** it does, **when** it fails and **how** it is used with an example. The **how it is built** goes in normal `//` comments, next to the code.

## Mission

A question, a documented function to put in order and a function that must keep what its documentation promises.
