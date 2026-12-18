---
title: "Lifetimes"
summary: "Annotating how long references live with 'a."
zone: 6
order: 8
xp: 80
exercises: [life-quiz, life-fill, life-words]
---

In the Ownership Forest you saw that Rust does not let a reference live longer than the data it points to: no dangling references. The compiler almost always checks this on its own. But there are cases where it needs you to **tell** it how the references relate. That is what **lifetimes** are for.

## The problem

A function that returns the longer of two texts:

```rust compile_fail=E0106
fn longest(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    println!("{}", longest("swamp", "river"));
}
```

The compiler says it is missing a *lifetime specifier*. Think like it does: the function returns a reference, but borrowed from `x` or from `y`? It depends on the data, so it cannot know how long it will be valid. And without knowing that, it cannot check that nobody uses it once it no longer exists.

## Annotating with `'a`

A lifetime is a name for "the time a reference lives". It is written with an apostrophe, usually `'a`, and declared between `<>` like a generic:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let a = String::from("swamp");
    let b = String::from("pond");
    println!("{}", longest(&a, &b)); // swamp
}
```

It reads: "there is a time `'a`; `x` and `y` live at least `'a`, and what I return also lives `'a`". In practice, `'a` ends up being the **shorter** of the two: the result is valid as long as both texts are.

Important: annotations **do not change** how long anything lives. They only describe the relationship so the compiler can check it.

## The compiler checks it

With that information, Rust catches this error:

```rust compile_fail=E0597
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let a = String::from("swamp");
    let result;
    {
        let b = String::from("pond");
        result = longest(&a, &b);
    }
    println!("{result}");
}
```

`b` disappears when the braces close, but `result` is used afterwards. Here `result` would be `"swamp"`, which is still alive, but the compiler does not know that: by the signature, the result could come from `b`. So it says `b` does not live long enough. Better one warning too many than a dangling reference.

## Only what is needed

If the result only depends on one of the parameters, only that one gets `'a`:

```rust
fn first_or_default<'a>(list: &[&'a str], default: &'a str) -> &'a str {
    list.first().copied().unwrap_or(default)
}

fn announce<'a>(text: &'a str, speaker: &str) -> &'a str {
    println!("{speaker} announces something");
    text
}

fn main() {
    let names = ["Ferris", "Corro"];
    println!("{}", first_or_default(&names, "nobody"));
    let speaker = String::from("the witch");
    println!("{}", announce("Into the water!", &speaker));
}
```

In `announce`, `speaker` has no `'a`: the result never comes from it, so it can live less. In `first_or_default`, the `'a` goes on the `&str`s inside the slice, not on the slice: the returned text comes from inside the list.

## So why was it not needed before?

In the Forest you wrote `fn first_word(s: &str) -> &str` without any `'a`. It worked because there was only **one** input reference: if a reference is returned, it has to come from there. In those clear cases Rust fills in the lifetimes for you. You will see it in detail in the next lesson.

## Mission

One question, one gap and three functions that return borrowed texts.
