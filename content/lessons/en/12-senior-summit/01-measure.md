---
title: "Measure before optimizing"
summary: "Building in release, measuring with Instant and black_box, benchmarks and profilers, and why the algorithm matters more than tricks."
zone: 12
order: 1
xp: 80
exercises: [measure-quiz, measure-fill, perf-dedup]
---

Welcome to the Senior Summit, the last zone on the map. You already know how to write Rust that works; here you will learn to write Rust that **lasts**: fast when it needs to be, with APIs that are a pleasure to use and with an architecture that withstands change. We start with performance, and the first rule of performance is: **do not guess, measure**.

## Debug and release

`cargo run` and `cargo test` build in **debug** mode: fast to compile, easy to debug and slow to run (no optimizations, with overflow checks). To measure performance you always use **release**:

```text
cargo run --release
cargo build --release   # the binary ends up in target/release/
```

The difference is usually 10 to 100 times. Measuring in debug and concluding that "Rust is slow" is the most common beginner mistake. In `Cargo.toml` you can tune the release profile, for example with `lto = true` or `codegen-units = 1`, which take longer to compile and sometimes gain a bit more.

## Measuring with `Instant`

For a quick measurement, `std::time::Instant` gives the time of a clock that only moves forward:

```rust
use std::hint::black_box;
use std::time::Instant;

fn sum_of_squares(n: u64) -> u64 {
    (1..=n).map(|x| x * x).sum()
}

fn main() {
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..100 {
        total += sum_of_squares(black_box(1_000));
    }
    let elapsed = start.elapsed();
    println!("total {total} in {elapsed:?}");
}
```

- `start.elapsed()` gives a `Duration`, which prints with units (`1.2ms`).
- Repeat the operation many times: a single run is too short and noisy to measure.
- `std::hint::black_box` tells the compiler "I do not know what is in here". Without it, in release, the optimizer could compute `sum_of_squares(1_000)` at compile time or even delete the loop, and you would measure **nothing**.

## Real benchmarks

`Instant` is good for getting an idea. To compare two versions of a function rigorously, the community uses crates such as **criterion** or **divan**: they warm up the cache, repeat thousands of times, compute the variation and tell you whether a change is a real improvement or noise. They go in the `benches/` folder and run with `cargo bench`.

And when you do not know **where** the time goes, you use a **profiler**: `perf` on Linux, Instruments on macOS, or `cargo flamegraph`, which draws a chart where the widest functions are the ones spending the most time. Almost always the culprit is a single function, and almost never the one you imagined.

## The algorithm first

Before thinking about tricks, look at the **order of complexity**. Finding duplicates by comparing each element with every other is O(n²); with a `HashSet` it is O(n):

```rust
use std::collections::HashSet;

fn has_duplicates_slow(values: &[u32]) -> bool {
    for i in 0..values.len() {
        for j in (i + 1)..values.len() {
            if values[i] == values[j] {
                return true;
            }
        }
    }
    false
}

fn has_duplicates(values: &[u32]) -> bool {
    let mut seen = HashSet::new();
    values.iter().any(|v| !seen.insert(v))
}

fn main() {
    let values: Vec<u32> = (0..2_000).collect();
    println!("{} {}", has_duplicates_slow(&values), has_duplicates(&values));
}
```

`HashSet::insert` returns `false` if the value was already there, and `any` stops as soon as it finds one. With 2,000 values the slow version makes about two million comparisons; with two million values it would make two **trillion**, and the fast one, two million insertions. No micro-optimization makes up for a worse algorithm.

## The common-sense checklist

Once you have measured and know which part is slow:

1. Can I use a better algorithm or structure (`HashMap`, `BTreeMap`, sorting once and searching with `binary_search`)?
2. Am I doing extra work: clones, intermediate `collect`s, recomputing the same thing in a loop?
3. Am I asking for more memory than needed? (The next lesson is about that.)
4. Only then: low-level tricks, `unsafe`, SIMD, parallelism with threads.

And after every change, **measure again**. A change that does not improve the measurement gets undone, because the simplest code always wins a tie.

## Mission

A question about how to measure, a few gaps with `Instant` and `black_box`, and three functions that have to handle 200,000 values without breaking a sweat.
