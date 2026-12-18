---
title: "unsafe and raw pointers"
summary: "What unsafe allows (and what it does not), the raw pointers *const T and *mut T, and unsafe functions."
zone: 11
order: 5
xp: 80
exercises: [unsafe-quiz, rawptr-fill, rawptr-tools]
---

Everything you have written so far was **safe** Rust: the compiler checked that no reference is left dangling, that nobody writes while someone else reads and that there are no data races. But some correct things are beyond what the compiler can check: talking to hardware, calling a library written in C or building data structures like `Vec`. That is what `unsafe` is for.

## What `unsafe` means

An `unsafe { ... }` block does not turn off the borrow checker or the types. It only unlocks **five extra superpowers**:

1. Dereferencing a raw pointer.
2. Calling an `unsafe` function (including C ones).
3. Reading or modifying a `static mut` variable.
4. Implementing an `unsafe` trait.
5. Reading the fields of a `union`.

In exchange, **you** promise that what you do inside is correct. If you get it wrong, the result is *undefined behavior* (UB): the program may crash, give absurd results or seem to work until the worst possible moment. `unsafe` does not mean "dangerous code"; it means "code the compiler cannot verify, so a person verifies it".

## Raw pointers

You already know the references `&T` and `&mut T`, which always point to something valid. **Raw pointers** are their version without guarantees:

- `*const T`: a pointer to a `T` that is not modified through it.
- `*mut T`: a pointer to a `T` that can be modified.

They can be null, point to freed memory or be misaligned, and the compiler does not check how many point to the same place. **Creating them is safe**; what needs `unsafe` is **dereferencing** them:

```rust
fn main() {
    let mut gold = 10;

    let read = &raw const gold;
    let write = &raw mut gold;
    println!("address: {read:?}");

    // SAFETY: `write` and `read` point to `gold`, which is alive and not borrowed elsewhere.
    unsafe {
        *write += 5;
        println!("gold: {}", *read);
    }
}
```

- `&raw const gold` and `&raw mut gold` create raw pointers directly. You can also convert a reference: `&gold as *const i32`.
- Here there is a read pointer and a write pointer to the same value at once. With references it would be impossible; with raw pointers it is allowed, and using them correctly is your responsibility.
- The `// SAFETY:` comment explains **why** the block is correct. It is the custom across the whole Rust ecosystem: every `unsafe` comes with its justification.

## Null pointers and arithmetic

A raw pointer can be null, and you check that with `is_null`. With `add` you move `n` elements (not bytes) from a pointer:

```rust
use std::ptr;

fn main() {
    let chest = [3, 1, 4, 1, 5];
    let start: *const i32 = chest.as_ptr();

    // SAFETY: indices 0 and 4 are inside `chest`, which outlives the pointer.
    let (first, last) = unsafe { (*start, *start.add(4)) };
    println!("{first} ... {last}");

    let nothing: *const i32 = ptr::null();
    println!("null? {}", nothing.is_null());
}
```

`as_ptr()` gives a pointer to the first element of an array, a slice or a `Vec`. `start.add(4)` points to the fifth. If you went too far (`start.add(10)`) and read it, that would be UB: nobody checks it for you.

## `unsafe` functions

A function is marked `unsafe fn` when its caller has to meet some condition the compiler cannot check. That condition is documented in a `# Safety` section:

```rust
/// Reads the value at `ptr`.
///
/// # Safety
///
/// `ptr` must be non-null, aligned and point to a live `u32`.
unsafe fn read_coins(ptr: *const u32) -> u32 {
    // SAFETY: the caller promises that `ptr` is valid.
    unsafe { *ptr }
}

fn main() {
    let coins = 42;
    // SAFETY: `&coins` is a valid pointer to a live `u32`.
    let value = unsafe { read_coins(&coins) };
    println!("{value}");
}
```

Two things to notice:

- Calling `read_coins` needs `unsafe`. Passing `&coins` where a `*const u32` is expected works because a reference converts to a raw pointer on its own.
- **Inside** an `unsafe fn` you also need an `unsafe` block for the dangerous operations. That way each operation gets its own `// SAFETY:` and it is clear which part is the delicate one. In edition 2024, forgetting it gives the `unsafe_op_in_unsafe_fn` warning.

## What `unsafe` does not allow

Inside `unsafe` the rules of references **still apply**. This does not compile, with `unsafe` or without it:

```rust compile_fail=E0499
fn main() {
    let mut torch = 1;
    unsafe {
        let a = &mut torch;
        let b = &mut torch;
        *a += 1;
        *b += 1;
    }
}
```

`unsafe` only adds the five superpowers; everything else is checked the same way. That is why good `unsafe` code is **small**: a few lines, well justified, surrounded by safe Rust.

## Mission

A question about what `unsafe` unlocks, a few gaps with raw pointers and three tools that work with them.
