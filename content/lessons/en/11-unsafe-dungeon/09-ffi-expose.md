---
title: "Rust for C"
summary: "The way back: extern \"C\" functions written in Rust, callbacks, #[repr(C)] structs and opaque handles with Box::into_raw."
zone: 11
order: 9
xp: 80
exercises: [repr-quiz, callback-fill, tally-handle]
---

FFI works in both directions. Besides calling C from Rust, you can write functions in Rust that C (or Python, Swift, Node...) calls as if they were C. That is how many projects rewrite parts of a program in Rust bit by bit without throwing the rest away.

## `extern "C"` functions in Rust

A normal Rust function uses the Rust ABI, which is not stable. For C to be able to call it, you write `extern "C" fn`:

```rust
use std::ffi::c_int;

/// Doubles a number. Callable from C as `int fq_double(int x);`.
#[unsafe(no_mangle)]
pub extern "C" fn fq_double(x: c_int) -> c_int {
    x.wrapping_mul(2)
}

fn main() {
    println!("{}", fq_double(21));
}
```

- `#[unsafe(no_mangle)]` tells the compiler not to change the function's name (Rust normally "decorates" it to tell apart functions with the same name in different modules). That way C finds it as `fq_double`. It is an `unsafe` attribute because two functions with the same name in the whole program would be UB: you guarantee the name is unique. That is why a prefix such as `fq_` is common.
- For C to use it, the crate is compiled as a C dynamic or static library, with `crate-type = ["cdylib"]` or `["staticlib"]` in the `[lib]` section of `Cargo.toml`. The **cbindgen** tool generates the `.h` for C from your code.
- A `panic!` cannot cross into C: if an `extern "C"` function panics, the program **aborts**. In an API for C, return error codes instead of panicking.

## Callbacks: C calls your code

Many C functions take a function pointer to call later. The classic example is `qsort`, which sorts any array using the comparison function you give it. That function has to be `extern "C"`:

```rust
use std::ffi::{c_int, c_void};

unsafe extern "C" {
    fn qsort(
        base: *mut c_void,
        count: usize,
        size: usize,
        compare: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

extern "C" fn by_value(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort only passes pointers to elements of our [i32] array.
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}

fn main() {
    let mut loot = [40, 7, 23, 1];
    // SAFETY: `loot` has `loot.len()` elements of `size_of::<i32>()` bytes, and `by_value` compares i32s.
    unsafe {
        qsort(loot.as_mut_ptr().cast(), loot.len(), size_of::<i32>(), by_value);
    }
    println!("{loot:?}"); // [1, 7, 23, 40]
}
```

- `c_void` is C's `void`: `*mut c_void` is "a pointer to anything". `cast()` turns a pointer into another with the same mutability.
- `a.cmp(&b) as c_int` takes advantage of `Ordering` being -1, 0 or 1: exactly what `qsort` expects.
- The comparison is an `extern "C" fn` even though it is written in Rust. A pointer to a normal Rust function would not match the type.

## `#[repr(C)]` structs

Rust reorders a struct's fields however it likes to save memory; C lays them out in the order they are declared. To pass a struct between the two, mark it `#[repr(C)]`, and then its memory is exactly as in C:

```rust
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[unsafe(no_mangle)]
pub extern "C" fn fq_midpoint(a: Point, b: Point) -> Point {
    Point { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0 }
}

fn main() {
    let mid = fq_midpoint(Point { x: 0.0, y: 0.0 }, Point { x: 4.0, y: 2.0 });
    println!("{mid:?}");
}
```

Only types with a known representation cross over well: numbers, pointers, and `#[repr(C)]` structs and enums. A `String`, a `Vec` or a `&str` have no C equivalent.

## Opaque handles

What if you want to give C a complex Rust object, with a `Vec` or a `HashMap` inside? You give it an **opaque handle**: a pointer that C keeps and hands back to you, but never looks inside. The pattern uses `Box`:

- `Box::into_raw(Box::new(value))` moves the value to the heap and gives you a `*mut T`, **without** freeing it. From that moment, the value is the responsibility of whoever holds the pointer.
- `Box::from_raw(ptr)` does the opposite: it gets the `Box` back, which frees the value when dropped. It is called only once, in the free function.

```rust
pub struct Inventory {
    items: Vec<String>,
}

#[unsafe(no_mangle)]
pub extern "C" fn fq_inventory_new() -> *mut Inventory {
    Box::into_raw(Box::new(Inventory { items: Vec::new() }))
}

/// # Safety
///
/// `inv` must come from `fq_inventory_new` and not have been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_inventory_add_torch(inv: *mut Inventory) {
    // SAFETY: the caller promises `inv` is a live inventory.
    let inv = unsafe { &mut *inv };
    inv.items.push(String::from("torch"));
}

/// # Safety
///
/// `inv` must be null or come from `fq_inventory_new`. It must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_inventory_free(inv: *mut Inventory) {
    if !inv.is_null() {
        // SAFETY: `inv` came from Box::into_raw and is freed only once.
        drop(unsafe { Box::from_raw(inv) });
    }
}

fn main() {
    let inv = fq_inventory_new();
    // SAFETY: `inv` is live until the free call, and is not used after it.
    unsafe {
        fq_inventory_add_torch(inv);
        println!("items: {}", (*inv).items.len());
        fq_inventory_free(inv);
    }
}
```

Notice that the functions that take the handle are `unsafe extern "C" fn`: they have no way to check that the pointer is valid, so that is the caller's responsibility. And notice that `free` accepts a null pointer and does nothing, as C's `free` does: it is a common courtesy in APIs for C.

## Mission

A question about `#[repr(C)]`, a few gaps in a callback for `qsort` and a counter that C can create, use and free through an opaque handle.
