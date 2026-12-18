---
title: "The Dungeon Keeper"
summary: "Final boss: a macro that generates commands and a Vec built by hand over raw memory."
zone: 11
order: 10
xp: 200
boss: true
exercises: [boss-commands, boss-minivec]
---

In the depths of the Unsafe Dungeon, where the compiler can no longer see, the Keeper awaits. It does not guard treasure: it guards Rust's two most powerful tools, the ones that write code and the ones that work without a safety net. To let you out towards the Summit, it asks you to prove you can use both.

## Trial 1: the grimoire of commands

The dungeon's text games understand orders such as `lumen` or `aperio`. Every time someone adds a command, three places must be touched: the enum, the function that gives its word and the one that recognizes it. The Keeper wants **a macro** to generate everything from a single list.

```text
commands! {
    enum Spell {
        Light = "lumen",
        Open = "aperio",
    }
}
```

- The macro receives `enum Name { Variant = "word", ... }`, with at least one variant and an optional trailing comma. It already generates the enum (with `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`).
- You add three things to the `impl`: `ALL`, a constant with every variant in the order they were written; `word(self)`, which gives the word of each one; and `parse(text)`, which finds the variant by its word.
- `parse` is forgiving: it ignores case and the spaces on both sides, so `"  LuMeN "` is `Light`. If there is none, `None`.

The Keeper's advice: each of the three pieces is a different repetition over the same `$variant` and `$word` variables. `str::eq_ignore_ascii_case` compares two texts ignoring case.

## Trial 2: the bottomless chest

Every `Vec` you have used is, on the inside, a pointer, a capacity and a length, plus a little very careful `unsafe`. The Keeper asks you to build your own, `MiniVec<T>`, over raw memory.

To ask for memory without `Vec` you use `std::alloc`, and that is already written in `grow`:

- `Layout::array::<T>(n)` describes the memory for `n` values of type `T` (size and alignment).
- `alloc::alloc(layout)` reserves that memory **uninitialized**; `alloc::realloc` enlarges it, moving whatever was there; `alloc::dealloc(ptr, layout)` gives it back, with the **same** layout it was requested with.
- `NonNull<T>` is a `*mut T` that is never null. `NonNull::dangling()` is a well-aligned pointer that points to nothing, for when there is no memory yet.

Your part:

- `push` grows if `len == cap` and writes the value right after the last one. To write into uninitialized memory use `ptr.write(value)`: a normal assignment (`*ptr = value`) would try to drop "what was there", which is garbage.
- `pop` takes out the last value and gives you ownership, with `ptr.read()`. After reading it, that slot no longer counts as initialized.
- `get(i)` gives `None` out of range, and `as_slice` gives the first `len` values as a `&[T]`.
- The `Drop` must drop every value left **and then** give the memory back. If you forget the first part, the `String`s you store are never freed; if you drop a value you already took out with `pop`, that is a *double free*, and that is UB.

Remember the invariant on every line: the first `len` slots are initialized, and no others. Every `unsafe` in your code should be justifiable with it in its `// SAFETY:`.

Pass both trials to earn the dungeon badge.
