---
title: "Procedural macros"
summary: "Macros that are programs: derive, attribute and function-like macros that receive and return a TokenStream."
zone: 11
order: 4
xp: 80
exercises: [proc-quiz, proc-kind-quiz, proc-fill]
---

Every time you write `#[derive(Debug)]` you are using a **procedural macro**. Unlike `macro_rules!`, which matches patterns, a procedural macro is a **normal Rust function** that runs while you compile: it receives the code as a list of tokens and returns another list of tokens. Inside, it can do anything a program does: walk, count, decide.

## The three kinds

| Kind | Used like this | Receives |
| --- | --- | --- |
| *derive* | `#[derive(Hello)] struct Ferris;` | the struct or enum; it **adds** code after it |
| attribute | `#[route(GET, "/")] fn index() {}` | the attribute's arguments and the item; it **replaces** it |
| function-like | `sql!(SELECT * FROM users)` | whatever is inside the parentheses; it **replaces** it |

The derives you use every day (`Debug`, `Clone`, serde's `Serialize`...) are of the first kind. Many web frameworks use attributes to declare routes, and `#[tokio::main]`, which you saw in the citadel, is an attribute macro too.

## A separate crate

A procedural macro has to live in **its own crate**, of a special kind. In its `Cargo.toml`:

```toml
[lib]
proc-macro = true
```

That crate is compiled first, so that the compiler can **run it** while compiling the crates that use it. That is why a procedural macro cannot be used inside the same crate that defines it, and why the examples in this lesson show their use in the documentation, with `///`: it is exactly how real crates do it, and `cargo test` runs those examples.

## TokenStream: code as data

The `proc_macro` crate, which ships with the compiler, provides the `TokenStream` type: a sequence of `TokenTree`s, each of which is an identifier (`Ident`), a punctuation sign (`Punct`), a literal (`Literal`) or a group in parentheses, brackets or braces (`Group`).

This is the simplest procedural macro: a function-like macro that generates a function:

```rust
//! ```
//! use answers::make_answer;
//!
//! make_answer!();
//!
//! assert_eq!(answer(), 42);
//! ```
use proc_macro::TokenStream;

/// Generates `fn answer() -> u32` that returns 42.
#[proc_macro]
pub fn make_answer(_input: TokenStream) -> TokenStream {
    "fn answer() -> u32 { 42 }".parse().unwrap()
}
```

- `#[proc_macro]` marks a function-like macro; its name is the function's name, `make_answer`.
- `.parse()` turns a text into a `TokenStream`. It is the simplest way to generate code; if the text is not valid Rust, the `unwrap` fails and the error shows up **when compiling** the crate that uses the macro.

## A derive macro by hand

A derive receives the whole item (`struct Ferris;`) and returns **extra** code that is added after it. This one looks for the type's name, which is the identifier right after `struct` or `enum`:

```rust
//! ```
//! use greeting::Hello;
//!
//! #[derive(Hello)]
//! struct Ferris;
//!
//! #[derive(Hello)]
//! enum Slime {
//!     Green,
//! }
//!
//! assert_eq!(Ferris::hello(), "Hello, I am Ferris!");
//! assert_eq!(Slime::hello(), "Hello, I am Slime!");
//! let _ = Slime::Green;
//! ```
use proc_macro::{TokenStream, TokenTree};

/// Adds `fn hello() -> &'static str` to a struct or enum.
#[proc_macro_derive(Hello)]
pub fn derive_hello(input: TokenStream) -> TokenStream {
    let mut tokens = input.into_iter();
    let mut name = None;
    while let Some(token) = tokens.next() {
        if let TokenTree::Ident(word) = &token {
            if word.to_string() == "struct" || word.to_string() == "enum" {
                name = tokens.next().map(|t| t.to_string());
                break;
            }
        }
    }
    let name = name.expect("#[derive(Hello)] only works on a struct or an enum");
    format!("impl {name} {{ pub fn hello() -> &'static str {{ \"Hello, I am {name}!\" }} }}")
        .parse()
        .unwrap()
}
```

- `#[proc_macro_derive(Hello)]` registers the derive under the name `Hello`.
- The loop skips any attributes and visibility (`pub`) that may come first, until it finds `struct` or `enum`.
- A `panic!` (or an `expect`) inside a procedural macro becomes a **compile error** for whoever uses it, with that message.

## An attribute macro

An attribute macro receives two `TokenStream`s: the attribute's arguments and the marked item. What it returns **replaces** the item, so it usually returns it along with something else. This one leaves the function untouched and adds a constant with its arguments:

```rust
//! ```
//! use routes::route;
//!
//! #[route(GET, "/dungeon")]
//! fn dungeon() -> &'static str {
//!     "welcome"
//! }
//!
//! assert_eq!(ROUTE, "GET, \"/dungeon\"");
//! assert_eq!(dungeon(), "welcome");
//! ```
use proc_macro::TokenStream;

/// Keeps the item and adds `const ROUTE: &str` with the attribute's arguments.
#[proc_macro_attribute]
pub fn route(args: TokenStream, item: TokenStream) -> TokenStream {
    let route = format!("const ROUTE: &str = {:?};", args.to_string());
    let mut output: TokenStream = route.parse().unwrap();
    output.extend(item);
    output
}
```

`args.to_string()` turns the tokens back into text (the compiler decides the spacing, so do not rely on it for anything important), and `{:?}` writes it as a string literal with its quotes escaped.

## syn and quote

Processing tokens by hand, as here, is good for understanding what happens, but in real projects almost everyone uses two crates:

- **syn** turns the `TokenStream` into a typed tree: `DeriveInput` gives you the name, the fields and the generics directly.
- **quote** generates code with a syntax similar to `macro_rules!`: `quote! { impl #name { ... } }`.

With them, this lesson's derive is five lines and also works with generics. If one day you write a derive for your crate, start there.

## When to write one?

Procedural macros are the most powerful tool and the most expensive: one more crate, slower compilation and harder-to-read errors. Use them when they really save a lot of repeated code for your library's users, as serde does with `#[derive(Serialize)]`. For everything else, a function, a trait or a `macro_rules!` is usually enough.

## Mission

Two questions about the kinds of procedural macros and a few gaps in a derive.
