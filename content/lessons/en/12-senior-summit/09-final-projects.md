---
title: "Final projects"
summary: "Four real projects to build on your machine with Cargo, with milestones, tips and a checklist to know when they are done."
zone: 12
order: 9
xp: 150
exercises: []
---

You have come a long way: from `println!` to macros, `unsafe`, async and architecture. But you learn to program by **building projects**, not exercises. An exercise has a solution and tests someone wrote for you; a project forces you to decide the structure, to make mistakes, to read crate documentation and to finish something that works end to end.

This lesson has no exercises in the browser. Pick **at least one** of these projects, build it on your machine with `cargo new`, and when it meets its checklist, mark this lesson as complete.

## How to work

- One git repository per project, with small commits.
- Tests from the start: `cargo test` green before every commit.
- `cargo clippy` and `cargo fmt` with no warnings.
- A `README.md` that explains what it does and how to use it.
- Start with the simplest thing that works end to end and keep adding. A small finished project is worth more than a huge half-done one.

## Project 1: `busca`, a text searcher

A command-line tool that searches for a text in files, `grep`-style.

```text
busca [--ignore-case] [--count] <text> <file>...
```

Milestones:

1. Search one file and print the matching lines, with their line number.
2. Several files: each line is prefixed with `file:line:`.
3. `--ignore-case` and `--count` options (only how many matches per file).
4. Clear errors: a file that does not exist, no arguments (show the help), an exit code other than 0 if something fails.
5. Extra: walk folders recursively; search in parallel with threads (zone 9).

This is how the argument parsing can start, kept apart from input and output so it can be tested:

```rust
use std::env;

#[derive(Debug, PartialEq)]
struct Options {
    pattern: String,
    files: Vec<String>,
    ignore_case: bool,
    count: bool,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut ignore_case = false;
    let mut count = false;
    let mut rest = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--ignore-case" => ignore_case = true,
            "--count" => count = true,
            flag if flag.starts_with("--") => return Err(format!("unknown option: {flag}")),
            _ => rest.push(arg.clone()),
        }
    }
    let (pattern, files) = rest.split_first().ok_or("missing the text to search for")?;
    if files.is_empty() {
        return Err("missing at least one file".to_string());
    }
    Ok(Options { pattern: pattern.clone(), files: files.to_vec(), ignore_case, count })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(options) => println!("{options:?}"),
        Err(e) => println!("usage: busca [--ignore-case] [--count] <text> <file>...\n{e}"),
    }
}
```

Crates that can help when you want to go further: **clap** (arguments), **anyhow** (errors), **walkdir** (folders).

## Project 2: `cofre`, a persistent key-value store

A small database that stores key-value pairs and survives closing the program.

```text
cofre set <key> <value>
cofre get <key>
cofre rm <key>
```

Milestones:

1. An in-memory `HashMap<String, String>`, with its API (`set`, `get`, `remove`) and tests.
2. Persistence with a **log**: each operation is appended to a file; on startup, the log is read and the map is rebuilt.
3. Compaction: when the log grows a lot, rewrite it with only the current state (write to a new file and rename it, so no data is lost if it is cut off halfway).
4. Well-designed errors (lesson 6): corrupt file, malformed line, with the line number.
5. Extra: a `Storage` port (lesson 7) with an in-memory adapter for the tests and another on disk.

## Project 3: `taberna`, a chat with tokio

A TCP chat server where several clients connect and see each other's messages. You can try it with `nc localhost 7000` from several terminals.

Milestones:

1. A server with `tokio::net::TcpListener` that accepts connections and replies with a greeting.
2. One task per client that reads lines and forwards them to everyone through a `tokio::sync::broadcast` channel (zone 10).
3. Names: each client's first message is their name; messages go out as `name: text`.
4. Join and leave notices (`Ferris joined`), and a clean shutdown with `Ctrl+C` (`tokio::signal`).
5. Extra: commands such as `/list` and `/whisper name text`; integration tests that connect real clients.

## Project 4: your own crate

Publish a small but polished library. The idea matters less than the finish: a parser for a simple format, a data structure, utilities for your favorite game.

The checklist:

1. An idiomatic API (lessons 4 and 5): `Debug` and the common traits, conversions, standard names.
2. Library errors (lesson 6) with a `#[non_exhaustive]` enum.
3. Documentation with examples that run as doc tests, and `#![warn(missing_docs)]`.
4. Tests, clippy with no warnings and a CI (for example, GitHub Actions) that checks everything on every push.
5. Version `0.1.0` published with `cargo publish`, following semver (zone 8) from then on.

## And next?

Some paths, depending on what you like:

- **Web and services**: axum, sqlx, serde, tracing.
- **Command line**: clap, ratatui for terminal interfaces.
- **Games**: Bevy, macroquad.
- **Systems and embedded**: *The Embedded Rust Book*, `no_std`.
- **Performance in depth**: *The Rust Performance Book*, rayon for parallelism.
- **Unsafe in depth**: *The Rustonomicon*.

And read other people's code: the popular crates on crates.io are a free school. Open the code of `anyhow`, `itertools` or `smallvec` and you will see many of this summit's ideas in practice.

When you have finished your project, mark this quest as complete and climb up to face the last boss.
