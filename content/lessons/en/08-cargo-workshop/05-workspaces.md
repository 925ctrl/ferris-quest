---
title: "Workspaces"
summary: "Several packages that grow together: one Cargo.lock, one target folder and path dependencies."
zone: 8
order: 5
xp: 60
exercises: [ws-quiz, ws-path-quiz, ws-build-order]
---

When a project grows a lot, a single package becomes too small. For example, a game may have the engine, the server, the level editor and a common library all three use. You could make four separate projects, but you would have four `Cargo.lock` files drifting apart and you would compile the same dependencies four times. That is what **workspaces** are for.

## A workspace

A workspace is a folder with a special `Cargo.toml`, which does not describe a package but a **list of members**:

```text
workshop/
├── Cargo.toml          ← the workspace one
├── Cargo.lock          ← a single one for all
├── target/             ← a single build folder
├── common/
│   ├── Cargo.toml
│   └── src/lib.rs
├── server/
│   ├── Cargo.toml
│   └── src/main.rs
└── editor/
    ├── Cargo.toml
    └── src/main.rs
```

```toml
[workspace]
resolver = "3"
members = ["common", "server", "editor"]
```

`resolver = "3"` picks the modern algorithm Cargo uses to resolve versions; it is the one 2024 edition packages use. Each member is a normal package, with its own `Cargo.toml`. What they share is:

- **A single `Cargo.lock`**: they all use exactly the same version of each dependency.
- **A single `target/` folder**: if `server` and `editor` use `serde`, it is compiled once.

## Path dependencies

For `server` to use the `common` library of the same workspace, it is declared with `path` instead of a crates.io version:

```toml
[package]
name = "server"
version = "0.1.0"
edition = "2024"

[dependencies]
common = { path = "../common" }
```

And in `server`'s code it is used like any other crate: `use common::...`. If a package name has dashes, like `game-common`, in code it is written with an underscore: `game_common`. Cargo builds `common` first and then `server`, because one depends on the other.

## Shared dependencies

If several members use the same crate, you can write its version once in the workspace and inherit it:

```toml
[workspace]
resolver = "3"
members = ["common", "server", "editor"]

[workspace.dependencies]
serde = { version = "1.0.219", features = ["derive"] }
```

```toml
[dependencies]
serde = { workspace = true }
```

That way, when you upgrade, you change one line instead of one per member.

## Commands in a workspace

From the root folder, commands act on all the members, and with `-p` (for *package*) you pick one:

```sh
cargo build              # builds all the members
cargo test               # runs the tests of all of them
cargo run -p server      # runs the `server` binary
cargo test -p common     # only the tests of `common`
```

## When to use a workspace?

When you have several crates that change together and you want them to share versions. To start, a package with `lib.rs` and `main.rs` is enough; when a part takes on a life of its own (a server and a client, an engine and its tools), it is time to split it into members.

## Mission

Two questions and the workshop's build planner: in which order the members are built.
