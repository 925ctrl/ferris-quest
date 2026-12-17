---
title: "Cargo, your backpack"
summary: "Creating, building and running projects with Cargo."
zone: 1
order: 4
xp: 40
exercises: [cargo-run-quiz, cargo-toml-quiz]
---

Compiling with `rustc` works for one file, but real programs have many files and use other people's code. That is what **Cargo**, Rust's project manager, is for. It was installed along with rustup.

## A new project

```sh
cargo new aventura
cd aventura
```

Cargo creates this layout:

```text
aventura/
├── Cargo.toml
└── src/
    └── main.rs
```

- `src/main.rs` already contains a "Hello, world!".
- `Cargo.toml` describes the project: name, version, Rust edition and **dependencies** (other people's libraries, called *crates*).

```toml
[package]
name = "aventura"
version = "0.1.0"
edition = "2024"

[dependencies]
```

## The commands you will use most

| Command | What it does |
| --- | --- |
| `cargo run` | Builds (if needed) and runs the program. |
| `cargo build` | Only builds. The executable ends up in `target/debug/`. |
| `cargo check` | Checks that the code compiles, without creating the executable. It is the fastest. |
| `cargo test` | Runs the tests (`#[test]`). This course's code challenges use tests like these. |
| `cargo build --release` | Builds with optimizations, for the final version. |

From now on, when you program on your computer, use `cargo run` instead of `rustc`.

## Mission

Answer the questions about Cargo.
