---
title: "Loops: loop and while"
summary: "Repeating code, leaving with break and returning a value from a loop."
zone: 1
order: 9
xp: 60
exercises: [loop-break-quiz, loop-fill-while, loop-countdown]
---

A **loop** repeats a block of code. Rust has three: `loop`, `while` and `for`. Today it is the first two.

## `loop`: forever (until `break`)

`loop` repeats endlessly. To get out you use `break`:

```rust
fn main() {
    let mut steps = 0;
    loop {
        steps += 1;
        if steps == 3 {
            break;
        }
    }
    println!("You took {steps} steps");
}
```

`break` can also **return a value**: the whole loop becomes an expression.

```rust
fn main() {
    let mut power = 1;
    let result = loop {
        power *= 2;
        if power > 100 {
            break power;
        }
    };
    println!("First power of 2 greater than 100: {result}");
}
```

## `while`: as long as it holds

`while` repeats as long as the condition is true. It checks the condition **before** each round:

```rust
fn main() {
    let mut hp = 10;
    while hp > 0 {
        println!("You have {hp} hit points left");
        hp -= 4;
    }
    println!("Defeated!");
}
```

See the danger? If `hp` never reached 0, the loop would never end. Always make sure something inside the loop moves the condition towards `false`.

## `continue`

`continue` skips the rest of the current round and moves on to the next one:

```rust
fn main() {
    let mut n = 0;
    while n < 6 {
        n += 1;
        if n % 2 == 0 {
            continue;
        }
        println!("{n} is odd");
    }
}
```

## Mission

In the last challenge you write a countdown that adds up numbers.
