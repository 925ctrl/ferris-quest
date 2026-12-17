---
title: "Installing Rust"
summary: "rustup, rustc and your first program compiled on your own computer."
zone: 1
order: 2
xp: 30
exercises: [install-rustup-quiz, install-compile-quiz]
---

The challenges in this course run in the browser, but sooner or later you will want Rust on your computer. You install it with **rustup**, the official installer.

## rustup

On macOS or Linux open a terminal and run:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows download `rustup-init.exe` from [rustup.rs](https://rustup.rs) and follow the steps.

rustup installs three tools:

- `rustc`: the compiler;
- `cargo`: the project manager (you will meet it in quest 4);
- `rustup`: updates Rust (`rustup update`) or installs other versions.

Check that everything works:

```sh
rustc --version
```

If you see something like `rustc 1.100.1`, you have Rust!

## Compiling by hand

Create a file called `main.rs` with this content:

```rust
fn main() {
    println!("Compiled on my computer!");
}
```

Compile it and run it:

```sh
rustc main.rs
./main
```

`rustc` creates an executable program called `main` (`main.exe` on Windows). You can run it as many times as you want without compiling again. If you change the code, you have to compile again.

## Mission

Answer the questions to continue along the path.
