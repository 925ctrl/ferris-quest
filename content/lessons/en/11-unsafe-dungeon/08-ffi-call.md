---
title: "Calling C"
summary: "FFI: declaring C functions with unsafe extern, the c_int and c_char types, and passing text with CString and CStr."
zone: 11
order: 8
xp: 80
exercises: [ffi-quiz, ffi-fill, libc-wrappers]
---

There are decades of libraries written in C: compression, cryptography, databases, the operating system itself. Rust can call them directly, with no layers in between, through the **FFI** (*Foreign Function Interface*). It is one of the most common uses of `unsafe`.

## Declaring C functions

To call a C function, you first have to tell Rust that it exists and what its signature is, in an `unsafe extern "C"` block. Every Rust program already links with the C standard library (*libc*), so its functions are available:

```rust
use std::ffi::c_int;

unsafe extern "C" {
    fn abs(x: c_int) -> c_int;
}

fn main() {
    // SAFETY: `abs` accepts any int (except the minimum, which overflows).
    let distance = unsafe { abs(-42) };
    println!("{distance}");
}
```

- `"C"` is the **ABI**: the convention for how arguments and results are passed between functions. C has its own, and Rust (which promises none) adapts when you ask it to.
- The block is `unsafe extern` because Rust **cannot check** that the signature you write is the real one. If you declare a type wrong, the result is UB. That is why, in practice, these declarations are generated automatically with **bindgen** from C's `.h` headers.
- `c_int` is "C's `int` on this platform". `std::ffi` has one for each C type: `c_char`, `c_long`, `c_double`...
- To link with another library, add `#[link(name = "z")]` above the block (or configure it in a *build script*); libc does not need it.

## `safe` functions inside the block

Calling a function declared in an `unsafe extern` block is `unsafe`, because C does not have Rust's guarantees. But if you **review** a function and see that it is safe for any argument, you can mark it `safe fn`, and then it is called without `unsafe`:

```rust
use std::ffi::c_int;

unsafe extern "C" {
    safe fn toupper(c: c_int) -> c_int;
}

fn shout(text: &str) -> String {
    text.bytes().map(|b| toupper(b.into()) as u8 as char).collect()
}

fn main() {
    println!("{}", shout("charge"));
}
```

`toupper` accepts any character and never touches memory, so it is a good candidate. (For real text use Rust's `to_uppercase`, which understands Unicode; `toupper` only knows ASCII.)

## Text: CString and CStr

Text is the delicate part. A Rust `&str` is a pointer **and a length**, and it can contain the byte 0. In C, a text is just a pointer to bytes that end in a 0 (*nul*). To cross the border there are two types:

| Type | Is like | For |
| --- | --- | --- |
| `CString` | `String` | creating in Rust a text that is passed to C (adds the final 0) |
| `CStr` | `&str` | reading in Rust a text that comes from C (or a `c"..."` literal) |

```rust
use std::ffi::{CStr, CString, c_char};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn main() {
    let name = CString::new("Ferris").expect("no interior nul bytes");
    // SAFETY: `name` is a valid nul-terminated string and stays alive during the call.
    let len = unsafe { strlen(name.as_ptr()) };
    println!("{len}"); // 6

    let literal: &CStr = c"dungeon";
    // SAFETY: a C string literal is always valid and nul-terminated.
    println!("{}", unsafe { strlen(literal.as_ptr()) }); // 7

    println!("{:?}", CString::new("a\0b").is_err()); // true
}
```

- `CString::new` fails if the text has a 0 in the middle, because C would take it as the end.
- `as_ptr()` gives the `*const c_char` that C expects.
- `c"..."` is a C string literal: a `&CStr` with the 0 already in place.

## The dangling pointer trap

This is **the** classic FFI mistake. Can you see the problem?

```text
let ptr = CString::new("Ferris").unwrap().as_ptr();
let len = unsafe { strlen(ptr) };
```

The `CString` is a temporary: it is freed at the end of the first line, and `ptr` is left pointing to freed memory. Reading it is UB, even if it sometimes "works". In a case as direct as this one, the compiler warns you:

```text
warning: this creates a dangling pointer because temporary `CString` is dropped at end of statement
  = help: bind the `CString` to a variable such that it outlives the pointer returned by `as_ptr`
```

But raw pointers have no lifetime, so as soon as the pointer goes through a function or a struct, the warning disappears. The rule: keep the `CString` in a variable that lives **as long as** C uses the pointer, as in the previous example.

## Reading text that comes from C

When a C function gives you back a `*const c_char`, you convert it with `CStr::from_ptr` and then to Rust text:

```rust
use std::ffi::{CStr, c_char};

unsafe extern "C" {
    fn strchr(s: *const c_char, c: i32) -> *const c_char;
}

fn after_at(email: &CStr) -> Option<String> {
    // SAFETY: `email` is a valid C string; strchr returns null or a pointer inside it.
    let found = unsafe { strchr(email.as_ptr(), b'@'.into()) };
    if found.is_null() {
        return None;
    }
    // SAFETY: `found` points inside `email`, which is nul-terminated and still alive.
    let rest = unsafe { CStr::from_ptr(found) };
    Some(rest.to_string_lossy().into_owned())
}

fn main() {
    println!("{:?}", after_at(c"ferris@rust.dev")); // Some("@rust.dev")
    println!("{:?}", after_at(c"no at sign")); // None
}
```

`to_string_lossy` turns the bytes into text, replacing with `�` anything that is not valid UTF-8 (C does not guarantee UTF-8). And notice the shape of the function: **on the outside** it is safe and takes Rust types; **on the inside** it makes the `unsafe` calls with their justification. It is lesson 6's safe abstraction applied to C, and it is how *wrappers* for C libraries are written.

## Mission

A question about CString, a few gaps in an `extern` declaration and three safe wrappers over libc functions.
