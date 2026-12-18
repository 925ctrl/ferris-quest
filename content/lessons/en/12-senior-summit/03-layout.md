---
title: "Memory and layout"
summary: "How much space your types take: size_of, padding, Option's niches and why the big variants of an enum must be shrunk."
zone: 12
order: 3
xp: 80
exercises: [layout-quiz, layout-fill, slim-enum]
---

Modern processors are incredibly fast at arithmetic and slow at fetching data from memory. That is why, in the code that works hardest, **how much space** your data takes and **how it is laid out** matter as much as the algorithm. Rust lets you see and control both.

## `size_of`

`std::mem::size_of::<T>()` gives the bytes a value of type `T` takes (it is in the prelude, so plain `size_of` is enough):

```rust
fn main() {
    println!("u8: {}", size_of::<u8>());
    println!("u64: {}", size_of::<u64>());
    println!("char: {}", size_of::<char>());
    println!("(u8, u32): {}", size_of::<(u8, u32)>());
    println!("String: {}", size_of::<String>());
    println!("Vec<u8>: {}", size_of::<Vec<u8>>());
    println!("&str: {}", size_of::<&str>());
}
```

Notice two things. `(u8, u32)` takes 8, not 5. And a `String` takes the same space whatever its text: it is a pointer, a capacity and a length (24 bytes on a 64-bit system). The text lives on the heap, separately.

## Alignment and padding

Every type has an **alignment**: a `u32` has to start at an address that is a multiple of 4. To meet it, the compiler inserts **padding**: empty bytes between fields. Rust, unlike C, may **reorder** a struct's fields so as little padding as possible is left:

```rust
struct Rust {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
struct LikeC {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    assert_eq!(size_of::<Rust>(), 8);
    assert_eq!(size_of::<LikeC>(), 12);
    let r = Rust { a: 1, b: 2, c: 3 };
    let c = LikeC { a: 1, b: 2, c: 3 };
    println!("{} {}", r.a + r.c + r.b as u8, c.a + c.c + c.b as u8);
}
```

With `#[repr(C)]` (which you saw in the dungeon) the fields go in the written order: `a`, 3 bytes of padding, `b`, `c` and 3 more of padding so that the next element of an array stays aligned. Without it, Rust puts `b` first and the two `u8`s together. That is why you must **not** rely on the order of fields in memory unless you use `#[repr(C)]`.

## Niches: `Option` for free

An `Option<T>` needs to store whether it is `Some` or `None`. But if `T` has impossible values, Rust uses one of them for `None`, and the `Option` takes no extra space. It is the **niche optimization**:

```rust
use std::num::NonZeroU32;

fn main() {
    assert_eq!(size_of::<Option<&u8>>(), size_of::<&u8>());
    assert_eq!(size_of::<Option<Box<u64>>>(), size_of::<Box<u64>>());
    assert_eq!(size_of::<Option<NonZeroU32>>(), 4);
    assert_eq!(size_of::<Option<u32>>(), 8);
    println!("niches work");
}
```

A reference or a `Box` is never null, so null represents `None`. `NonZeroU32` is never 0, so 0 represents `None`. A normal `u32` can be anything, so `Option<u32>` needs extra space (and with alignment, it goes up to 8). This also applies to your enums: a `bool` or a small enum leave niches that Rust takes advantage of.

## An enum takes as much as its biggest variant

An enum stores one variant at a time, so it takes as much as the **biggest** one, plus the tag. If a rare variant is huge, everyone pays:

```rust
enum Fat {
    Ping,
    Snapshot([u8; 1024]),
}

enum Slim {
    Ping,
    Snapshot(Box<[u8; 1024]>),
}

fn fat_bytes(message: &Fat) -> usize {
    match message {
        Fat::Ping => 0,
        Fat::Snapshot(data) => data.len(),
    }
}

fn slim_bytes(message: &Slim) -> usize {
    match message {
        Slim::Ping => 0,
        Slim::Snapshot(data) => data.len(),
    }
}

fn main() {
    println!("Fat: {} bytes", size_of::<Fat>());
    println!("Slim: {} bytes", size_of::<Slim>());
    let fat = [Fat::Ping, Fat::Snapshot([0; 1024])];
    let slim = [Slim::Ping, Slim::Snapshot(Box::new([0; 1024]))];
    let fat_total: usize = fat.iter().map(fat_bytes).sum();
    let slim_total: usize = slim.iter().map(slim_bytes).sum();
    assert_eq!(fat_total, slim_total);
}
```

A `Vec<Fat>` with a million `Ping`s would take a gigabyte; a `Vec<Slim>`, 8 megabytes. Putting the big variant in a `Box` moves it to the heap and leaves only a pointer in the enum. Clippy has a lint for this: `large_enum_variant`.

## Data together, fast traversals

Memory is brought into the processor cache in blocks of 64 bytes. Walking a `Vec<u32>` is very fast because each block brings 16 useful numbers. Walking a `Vec<Box<u32>>` forces a jump to a different address for each element. Two pieces of advice come from that:

- Prefer `Vec<T>` over `Vec<Box<T>>` and over linked lists, unless you have a reason.
- If a hot loop only looks at **one** field of a big struct, storing that field in its own `Vec` (*struct of arrays*) instead of a `Vec` of whole structs makes each cache block bring only useful data.

As always: you do this when the profiler asks for it, not by default.

## Mission

A question about niches, a few gaps with `size_of` and an enum you have to slim down without changing what it does.
