---
title: "Slices"
summary: "References to a piece of a text or an array."
zone: 2
order: 9
xp: 70
exercises: [slice-range-quiz, slice-fill-sum, slice-first-word]
---

A **slice** is a reference to part of a collection, instead of to the whole collection. It owns nothing: it just looks at a piece of something that belongs to someone else.

## Text slices

With a range in square brackets you take a piece of a text:

```rust
fn main() {
    let quest = String::from("Ownership Forest");
    let first = &quest[0..9];
    let last = &quest[10..16];
    println!("[{first}] [{last}]");
}
```

As with `for`, the end of the range is not included: `0..9` is positions 0 to 8. You can leave out one end: `&quest[..9]` starts at the beginning and `&quest[10..]` goes to the end.

```text
quest: O w n e r s h i p   F o r e s t
       0 1 2 3 4 5 6 7 8 9 10 ...    16
       └─ &quest[0..9] ─┘   └ &quest[10..] ┘
```

The type of a text slice is... `&str`. Now you know what a `&str` really is: a reference to a piece of text. Texts in quotes are slices of text stored inside the program.

**Careful**: positions are in **bytes**, not letters. A letter like `ñ` takes 2 bytes, and if you cut through the middle of one the program stops with a panic.

## Finding positions with `char_indices`

To cut at the right spot, `.char_indices()` goes through the text and gives you, for each letter, a tuple with its **byte position** and the letter itself. Those positions are always valid cutting points:

```rust
fn main() {
    let text = "año nuevo";
    for (i, c) in text.char_indices() {
        if c == ' ' {
            println!("The space is at byte {i}");
            println!("Before the space: {}", &text[..i]);
        }
    }
}
```

(`for (i, c) in ...` unpacks each tuple into two variables.)

## Slices protect the original

Since a slice is a borrow, the golden rule applies: while it exists, nobody can modify the original.

```rust compile_fail=E0502
fn main() {
    let mut name = String::from("Ferris the crab");
    let short = &name[..6];
    name.clear(); // empty the text: needs &mut
    println!("{short}");
}
```

Without this rule, `short` would point to a text that has been erased.

## Array slices

The same works with arrays. The type of a slice of `i32` is `&[i32]`:

```rust
fn total(values: &[i32]) -> i32 {
    let mut sum = 0;
    for v in values {
        sum += v;
    }
    sum
}

fn main() {
    let scores = [10, 20, 30, 40];
    println!("All: {}", total(&scores));
    println!("The middle two: {}", total(&scores[1..3]));
}
```

A function that takes `&[i32]` accepts a whole array or any piece of it.

## Mission

A question, a gap, and a function that returns the first word of a text as a slice.
