---
title: "Crates, packages and dependencies"
summary: "Binary and library crates, Cargo.toml, dependencies from crates.io and semver versions."
zone: 8
order: 4
xp: 70
exercises: [crate-quiz, semver-quiz, semver-check]
---

Rust does not ship with everything you will need: there are no random numbers, no web servers and no JSON reading in the standard library. Those come in **crates** written by the community, which Cargo downloads for you. In this lesson we look at what exactly a crate is and how to use other people's.

## Crate and package

- A **crate** is the unit `rustc` compiles: a tree of modules with a root. There are two kinds:
  - **binary**: it has `fn main` and becomes a program you run. Its root is `src/main.rs`.
  - **library**: it has no `main`; it offers functions and types for others to use. Its root is `src/lib.rs`.
- A **package** is what `cargo new` creates: a folder with a `Cargo.toml`. It can have at most one library and as many binaries as you want.

```text
smithy/
├── Cargo.toml
└── src/
    ├── lib.rs        ← library crate `smithy`
    ├── main.rs       ← binary crate `smithy`
    └── bin/
        └── forge.rs  ← another binary: `cargo run --bin forge`
```

A very common pattern: almost all the code goes in `lib.rs`, and `main.rs` is short and uses the library as if it belonged to someone else: `use smithy::forge;`. That way the logic can be tested and reused.

Crate names use underscores in code: a package called `my-workshop` is used as `my_workshop::...`.

## Adding dependencies

Public crates live on [crates.io](https://crates.io). To use one, you add it to the `[dependencies]` section of `Cargo.toml`, by hand or with a command:

```sh
cargo add rand
```

```toml
[package]
name = "smithy"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.9.1"
serde = { version = "1.0.219", features = ["derive"] }
```

On the next `cargo build`, Cargo downloads the crates (and those crates' dependencies), compiles them and gets them ready for `use rand::...` in your code. There is nothing else to install.

Some crates have **features**: optional parts that are only turned on if you ask for them, like `derive` in `serde`. That way you do not compile what you do not use.

## Semver versions

Crates number their versions with **semver**: `MAJOR.MINOR.PATCH`, for example `1.4.2`.

- **PATCH** goes up when bugs are fixed without changing anything public.
- **MINOR** goes up when new things are added without breaking the existing ones.
- **MAJOR** goes up when something breaks: code that used to compile may stop compiling.

When you write `rand = "0.9.1"`, Cargo does not read it as "exactly 0.9.1", but as "0.9.1 **or any newer compatible** version". It is called a *caret* requirement (it can also be written `"^0.9.1"`). Compatible means: the first number that is not zero does not change.

| Requirement | Accepts | Does not accept |
| --- | --- | --- |
| `1.4.2` | `1.4.2`, `1.4.9`, `1.7.0` | `1.4.1`, `2.0.0` |
| `0.9.1` | `0.9.1`, `0.9.5` | `0.9.0`, `0.10.0` |
| `0.0.3` | only `0.0.3` | `0.0.4` |

`0.x` versions are handled more carefully because, by convention, before `1.0` every minor version may break things.

## `Cargo.lock`

If the requirement accepts many versions, which one is used? The first time, Cargo picks the **newest compatible** one and writes it down in `Cargo.lock`. From then on it uses that one, even if others come out, so the project builds the same today and a year from now. With `cargo update` you ask it to pick the newest compatible one again.

- In a **program** (binary), `Cargo.lock` is kept in git: everyone uses exactly the same versions.
- In a **library** it can be kept too, but whoever uses it will resolve the versions their own way.

## Profiles: debug and release

`cargo build` compiles in **debug** mode: fast to compile, slow to run, with extra checks (like the panic on integer overflow). `cargo build --release` optimizes: it takes longer to compile and the program runs much faster. The code can tell which mode it is in:

```rust
fn main() {
    if cfg!(debug_assertions) {
        println!("debug mode: extra checks enabled");
    } else {
        println!("release mode");
    }
}
```

## Mission

Two questions and a semver version checker, like the one Cargo uses to choose.
