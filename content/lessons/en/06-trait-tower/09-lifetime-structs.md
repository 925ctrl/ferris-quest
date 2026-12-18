---
title: "Lifetimes in structs"
summary: "Structs that hold references, the elision rules and 'static."
zone: 6
order: 9
xp: 80
exercises: [lstruct-quiz, lstruct-fill, lstruct-scroll]
---

So far your structs **owned** their data: `String`, `Vec`, numbers. But a struct can also hold a reference, a "window" onto a text that lives somewhere else. Then Rust needs to know that the struct will not live longer than that text.

## A struct with a reference

```rust
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let scroll = String::from("Once upon a time there was a swamp. A frog lived there.");
    let first = scroll.split('.').next().unwrap_or("");
    let quote = Excerpt { part: first };
    println!("\"{}\"", quote.part);
}
```

`Excerpt<'a>` reads "an `Excerpt` that cannot live longer than `'a`, the lifetime of the reference it holds". The lifetime is declared like a generic and used on the field.

If the text disappears before the struct, the compiler catches it:

```rust compile_fail=E0597
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let quote;
    {
        let scroll = String::from("Once upon a time there was a swamp.");
        quote = Excerpt { part: &scroll };
    }
    println!("{}", quote.part);
}
```

## Methods: `impl<'a>`

As with generics, the `impl` declares the lifetime. A handy example: a reader that takes words out of a text without copying anything:

```rust
struct Reader<'a> {
    rest: &'a str,
}

impl<'a> Reader<'a> {
    fn new(text: &'a str) -> Self {
        Reader { rest: text }
    }

    fn next_word(&mut self) -> Option<&'a str> {
        let text = self.rest.trim_start();
        if text.is_empty() {
            return None;
        }
        let end = text.find(' ').unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

fn main() {
    let text = String::from("  croak  said the frog ");
    let mut reader = Reader::new(&text);
    while let Some(word) = reader.next_word() {
        println!("[{word}]");
    }
}
```

`find(' ')` gives the position of the first space (or `None`), and `split_at(n)` splits the text in two at that position. Look at the return type of `next_word`: `Option<&'a str>`. The words come from the **original text**, not from the reader, so they stay valid even if the `Reader` goes away.

## The elision rules

Why do you almost never write lifetimes? Because the compiler applies three rules to fill them in itself:

1. Each reference among the parameters gets its own lifetime.
2. If there is **exactly one** input reference, its lifetime goes to every output reference.
3. If a method takes `&self` or `&mut self`, the lifetime of `self` goes to the outputs.

If after the three rules there is still an output without a lifetime, you have to write it. That is why `fn first_word(s: &str) -> &str` works (rule 2) and `longest(x: &str, y: &str) -> &str` does not (two inputs, neither is `self`).

Rule 3 explains why `next_word` needs `&'a str` written out: without it, the word would be tied to the borrow of `self`, the reader, instead of to the text.

## `'static`

There is a special lifetime: `'static`, "lives for the whole program". Texts written between quotes in your code are `&'static str`, because they are stored inside the program itself:

```rust
fn greeting() -> &'static str {
    "Welcome to the tower!"
}

fn main() {
    println!("{}", greeting());
}
```

If one day the compiler suggests adding `'static` to fix a lifetime error, be suspicious: the real fix is almost always to return an owned value (`String`) or to rearrange who lives longer.

## References or owners?

Storing references in structs is powerful but ties the struct to the data. A good rule:

- Long-lived struct (a player, an inventory): owned fields, such as `String`.
- Quick view over data that already exists (a reader, a piece of text): references with a lifetime.

## Mission

One question, two gaps and a scroll that is read without copying a single letter.
