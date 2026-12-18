---
title: "Safe abstractions"
summary: "Wrapping unsafe inside safe functions: split_at_mut from the inside, invariants and when an API is unsound."
zone: 11
order: 6
xp: 80
exercises: [sound-quiz, split-fill, pair-mut]
---

The standard library is full of `unsafe`: `Vec`, `String`, `HashMap`, `Rc`, `Mutex`... And yet you use them without ever writing `unsafe`. The trick is the **safe abstraction**: a little `unsafe` code, well hidden inside a function or a type whose public API is safe and **cannot** cause UB, however it is used.

## `split_at_mut` from the inside

You want two `&mut` to the two halves of a slice. With normal references, the borrow checker will not let you: it sees two mutable borrows of the same slice and does not know they do not overlap.

```rust compile_fail=E0499
fn split_halves(values: &mut [u32], mid: usize) -> (&mut [u32], &mut [u32]) {
    (&mut values[..mid], &mut values[mid..])
}

fn main() {
    let mut row = [1, 2, 3, 4];
    let (left, right) = split_halves(&mut row, 2);
    left[0] = right[0];
}
```

But **we** know it is correct: the two halves share no element. This is how the standard library does it, with raw pointers:

```rust
use std::slice;

fn split_halves(values: &mut [u32], mid: usize) -> (&mut [u32], &mut [u32]) {
    let len = values.len();
    assert!(mid <= len, "mid out of bounds");
    let ptr = values.as_mut_ptr();
    // SAFETY: `mid <= len`, so both ranges are inside `values` and do not overlap.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut row = [1, 2, 3, 4];
    let (left, right) = split_halves(&mut row, 2);
    left[0] = right[0];
    right[1] = 40;
    println!("{row:?}"); // [3, 2, 3, 40]
}
```

- `slice::from_raw_parts_mut(ptr, len)` creates a `&mut [T]` from a pointer and a length. It is `unsafe` because the compiler cannot know whether those `len` elements exist or whether someone else is using them.
- The `assert!` is the key: it guarantees `mid` is inside the slice **before** entering `unsafe`. Without it, `split_halves(&mut row, 10)` would create a slice reaching outside the memory: UB from a safe function.
- The two slices we return borrow `values` (through the lifetime elision rules), so the borrow checker still protects the caller: while `left` and `right` exist, it cannot touch `row`.

In your real code, use the standard library's `values.split_at_mut(mid)`, which does exactly this.

## Invariants

A safe abstraction rests on **invariants**: conditions the type always guarantees. For example, a `Vec` guarantees that its first `len` elements are initialized and that `len <= capacity`. Its `unsafe` code relies on that, and the rest of its API (which is safe) never allows breaking it.

That is why the fields of types with `unsafe` inside are **private**: if anyone could write `v.len = 1000`, the invariant would fall.

```rust
pub struct Ring {
    slots: [u8; 4],
    start: usize, // invariant: always < 4
}

impl Ring {
    pub fn new() -> Ring {
        Ring { slots: [0; 4], start: 0 }
    }

    pub fn rotate(&mut self) {
        self.start = (self.start + 1) % 4; // keeps the invariant
    }

    pub fn front(&self) -> u8 {
        // SAFETY: `start < 4` always holds, so the index is in bounds.
        unsafe { *self.slots.get_unchecked(self.start) }
    }
}

fn main() {
    let mut ring = Ring::new();
    ring.rotate();
    println!("{}", ring.front());
}
```

`get_unchecked` is the version of `slots[i]` that does not check the index. It is only correct because `start` is private and every method keeps it below 4. (In practice, the compiler often removes the check in `slots[i]` on its own; measure before swapping one for the other.)

## Sound and unsound

A safe function is **sound** if no possible use from safe code can cause UB. If even one way exists, it is **unsound**, and that is a serious bug, even if "in practice nobody calls it like that".

This function is unsound:

```rust
pub fn read_any(ptr: *const u32) -> u32 {
    // NOT sound: nothing guarantees that `ptr` is valid.
    unsafe { *ptr }
}
```

It can be called from safe code with `read_any(std::ptr::null())`, and that is UB. There are two fixes: mark it `unsafe fn` (and document in `# Safety` what the caller must guarantee) or change its signature so that it only accepts valid things, such as a `&u32`.

The question you have to ask yourself in every abstraction is: **is there any way, from safe code, to break what my `unsafe` takes for granted?** Out-of-range indices, empty slices, the same element twice, values dropped too early, panics halfway through...

## Mission

A question about unsound functions, a few gaps in `split_halves` and a function that gives two `&mut` to two elements of a slice.
