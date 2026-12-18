---
title: "static mut, unsafe traits and unions"
summary: "The other superpowers: mutable global variables, traits that promise something and unions; and what counts as undefined behavior."
zone: 11
order: 7
xp: 80
exercises: [ub-quiz, static-quiz, union-bits]
---

You already know two of `unsafe`'s superpowers: raw pointers and `unsafe` functions. Three are left: `static mut`, `unsafe` traits and `union`s. And before using them, it is worth knowing exactly what must **never** happen.

## What undefined behavior is

The compiler optimizes by assuming that certain things **never** occur. If they do, the program no longer has any meaning: that is UB. The most important ones:

- Dereferencing a null, dangling (pointing to freed memory) or misaligned pointer.
- Reading uninitialized memory.
- Breaking the rules of references: a `&mut` that is not unique, or modifying something while a `&` to it exists.
- A data race: two threads accessing the same thing without synchronization, with at least one writing.
- Creating an invalid value: a `bool` that is neither 0 nor 1, a `char` outside Unicode, an enum with a variant that does not exist.

Notice that none of this is an error that "pops up": the program may work on your machine and fail on another, or with another compiler version. To catch it there is **Miri**, an interpreter that runs your tests and stops as soon as it detects UB (`cargo +nightly miri test`). If you write real `unsafe` code, run Miri on your tests.

## `static mut`

A `static` is a global variable: it exists for the whole program. If it is `static mut`, any part of the code can modify it, from any thread, and that is why reading or writing it is `unsafe`:

```rust
static mut VISITS: u32 = 0;

fn visit() {
    // SAFETY: this program has a single thread, so nobody else touches VISITS at the same time.
    unsafe {
        VISITS += 1;
    }
}

fn main() {
    visit();
    visit();
    // SAFETY: same as above.
    let total = unsafe { VISITS };
    println!("visits: {total}");
}
```

Even so, Rust sets limits: in edition 2024 it is **forbidden** to create a reference to a `static mut` (for example, with `println!("{}", VISITS)`, which takes `&VISITS`):

```text
error: creating a shared reference to mutable static
  = note: `#[deny(static_mut_refs)]` on by default
help: use `&raw const` instead to create a raw pointer
```

The truth is that you almost never need `static mut`. What you already know from the castle does the same **without** `unsafe`:

```rust
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static VISITS: AtomicU32 = AtomicU32::new(0);
static GUESTBOOK: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn visit(name: &str) {
    VISITS.fetch_add(1, Ordering::Relaxed);
    GUESTBOOK.lock().unwrap().push(name.to_string());
}

fn main() {
    visit("Ferris");
    visit("Corro");
    println!("{} visits: {:?}", VISITS.load(Ordering::Relaxed), GUESTBOOK.lock().unwrap());
}
```

A normal `static` (without `mut`) with a type that synchronizes internally, such as an atomic or a `Mutex`, is safe from any thread. It is the idiomatic way to have global state.

## `unsafe` traits

A trait is declared `unsafe trait` when implementing it is a **promise** the compiler cannot check, and other `unsafe` code relies on that promise. You already know two: `Send` and `Sync`. The compiler implements them only when it can prove them; if your type has a raw pointer inside, it cannot, and you have to promise it yourself:

```rust
use std::thread;

struct Beacon {
    ptr: *const u8, // raw pointers are neither Send nor Sync
}

impl Beacon {
    fn light(&self) -> u8 {
        // SAFETY: `ptr` always points to LIGHT, which lives forever and never changes.
        unsafe { *self.ptr }
    }
}

static LIGHT: u8 = 7;

// SAFETY: `ptr` always points to static data that is never modified.
unsafe impl Send for Beacon {}

fn main() {
    let beacon = Beacon { ptr: &LIGHT };
    let handle = thread::spawn(move || beacon.light());
    println!("{}", handle.join().unwrap());
}
```

You can also declare your own. This trait promises that the "all zeros" value is valid for the type, and a safe function relies on that promise:

```rust
use std::mem::MaybeUninit;

/// # Safety
///
/// A value of the type made only of zero bytes must be valid.
unsafe trait Zeroable: Sized {
    fn zeroed() -> Self {
        // SAFETY: the implementer promised that all-zero bytes are a valid value.
        unsafe { MaybeUninit::zeroed().assume_init() }
    }
}

// SAFETY: zero is a valid u32 and a valid f64.
unsafe impl Zeroable for u32 {}
// SAFETY: see above.
unsafe impl Zeroable for f64 {}

fn main() {
    println!("{} {}", u32::zeroed(), f64::zeroed());
}
```

`MaybeUninit<T>` is memory for a `T` that may not be valid yet; `assume_init` says "now it is". For a reference, zero would be a null pointer, and for a `NonZeroU32` it would be exactly the forbidden value: that is why this trait cannot be implemented for every type, and why it is `unsafe`.

## Unions

A `union` looks like a struct, but all its fields **share the same memory**: it stores only one at a time, and reading it as another type reinterprets the bytes. Writing a field is safe; reading is `unsafe`, because nobody knows which field was written:

```rust
#[repr(C)]
union Rune {
    number: u32,
    bytes: [u8; 4],
}

fn main() {
    let rune = Rune { number: 1 };
    // SAFETY: both fields are 4 bytes of plain data, and any bytes are a valid [u8; 4].
    let bytes = unsafe { rune.bytes };
    let little_endian = bytes == [1, 0, 0, 0];
    println!("{bytes:?} (little endian: {little_endian})");
}
```

Unions exist mostly for talking to C, which uses them a lot. In normal Rust code, an `enum` does the same while always knowing which variant is inside, and without `unsafe`. And for converting numbers from one type to another, the standard library already has safe versions such as `f32::to_bits` and `u32::to_le_bytes`.

## Mission

Two questions about UB and global state, and a union that turns floats into bits, along with a safe global counter.
