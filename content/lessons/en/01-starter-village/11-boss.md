---
title: "The Village Guardian"
summary: "Final boss: a temperature converter and the classic FizzBuzz."
zone: 1
order: 11
xp: 150
boss: true
exercises: [boss-celsius, boss-fizzbuzz]
---

The Village Guardian blocks the bridge to the Ownership Forest. To get through you have to beat its two trials, using everything you have learned: functions, types, `if` and loops.

## Trial 1: the magic thermometer

The Guardian measures temperature in degrees Fahrenheit, but you think in Celsius. The formula is:

```text
celsius = (fahrenheit - 32) × 5 / 9
```

Write the function that does the conversion. Remember that decimals matter: use `f64` and write the numbers with a dot (`32.0`, `5.0`, `9.0`).

## Trial 2: FizzBuzz

A programming-interview classic. For a number `n`:

- if it is divisible by 3 **and** by 5, the answer is `"FizzBuzz"`;
- if it is only divisible by 3, `"Fizz"`;
- if it is only divisible by 5, `"Buzz"`;
- otherwise, the number itself as text: `"7"`.

You need two new, very short things here.

**Returning a `String`.** A text in quotes, like `"Fizz"`, is a `&str`. To turn it into a `String` (a text the function can return and that can grow) use `String::from("Fizz")`.

**Turning a number into text.** Use `.to_string()`:

```rust
fn main() {
    let label = String::from("Fizz");
    let n = 7;
    let text = n.to_string();
    println!("{label} {text}");
}
```

And a tip worth gold: the order of the `if`s matters. If you first ask "is it divisible by 3?", 15 will never get to be `"FizzBuzz"`.

Beat both trials to earn the zone's badge.
