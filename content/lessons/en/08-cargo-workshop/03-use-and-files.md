---
title: "use, re-exports and files"
summary: "Shortening paths with use, publishing with pub use and spreading modules across files."
zone: 8
order: 3
xp: 60
exercises: [use-quiz, use-order, use-kitchen]
---

Writing `crate::workshop::tools::hammer()` every time gets tiring. With `use` you bring a name into your module once and then use it short. You already did this with `use std::collections::HashMap;`: now you will do it with your own modules.

## `use`: shortcuts for paths

```rust
mod workshop {
    pub mod tools {
        pub fn hammer() -> &'static str {
            "hammer"
        }

        pub fn saw() -> &'static str {
            "saw"
        }
    }
}

use workshop::tools;
use workshop::tools::saw;

fn main() {
    println!("{}", tools::hammer());
    println!("{}", saw());
}
```

`use` copies nothing and does not change visibility: it only creates a **shortcut** in the module where you write it. A `use` at the top of the file does not reach inside a child `mod`; inside each module you write the `use` lines it needs.

There is a Rust habit: for **functions**, bring in the parent module (`use workshop::tools;` and then `tools::hammer()`), so you can see where it comes from. For **types** (structs, enums, traits), bring in the whole type (`use std::collections::HashMap;`).

## `as`, groups and `*`

If two things have the same name, you can rename one with `as`:

```rust
use std::fmt::Result;
use std::io::Result as IoResult;

fn show() -> Result {
    Ok(())
}

fn read() -> IoResult<()> {
    Ok(())
}

fn main() {
    println!("{:?} {:?}", show(), read().is_ok());
}
```

And to bring several things from the same place you group them with braces; `self` inside the group is the module itself:

```rust
use std::collections::{HashMap, HashSet};
use std::rc::{self, Rc};

fn main() {
    let mut seen = HashSet::new();
    seen.insert("oak");
    let mut stock = HashMap::new();
    stock.insert("oak", 3);

    let shared = Rc::new(5);
    let weak: rc::Weak<i32> = Rc::downgrade(&shared);
    println!("{seen:?} {stock:?} {:?}", weak.upgrade());
}
```

There is also `use std::collections::*;`, which brings in **everything** public from a module. Use it sparingly: afterwards nobody knows where each name came from. Where it is common is in tests, with `use super::*;`, which you already know.

## `pub use`: re-exporting

A normal `use` is private: the shortcut only works inside your module. With `pub use` the shortcut becomes **part of your module** and others can use it too. That way you can organize your code inside into many modules but offer short paths outside:

```rust
mod kitchen {
    mod stove {
        pub fn boil(food: &str) -> String {
            format!("boiled {food}")
        }
    }

    mod oven {
        pub fn bake(food: &str) -> String {
            format!("baked {food}")
        }
    }

    pub use oven::bake;
    pub use stove::boil;
}

fn main() {
    // `stove` and `oven` are private, but their functions are offered from `kitchen`.
    println!("{}", kitchen::boil("rice"));
    println!("{}", kitchen::bake("bread"));
}
```

Whoever uses `kitchen` does not need to know that inside there is a stove and an oven. If tomorrow you move `boil` to another module, you change the `pub use` and nobody outside notices. Big libraries do this all the time: that is why you say `std::collections::HashMap` and not the real internal path where it is written.

## One module per file

Until now we wrote the contents of each module between braces. In a Cargo project, when a module grows, it moves to **its own file**. It is declared with `mod` and a semicolon, without braces, and Cargo looks for the contents in a file with that name:

```text
src/
├── main.rs        mod workshop;          ← declares the module
├── workshop.rs    pub mod tools;          ← contents of `workshop`
└── workshop/
    └── tools.rs   pub fn hammer() ...     ← contents of `workshop::tools`
```

- In `src/main.rs` (or `src/lib.rs`), `mod workshop;` means: "the contents of `workshop` are in `src/workshop.rs`".
- In `src/workshop.rs`, `pub mod tools;` means: "the contents of `tools` are in `src/workshop/tools.rs`".

The file `src/workshop/tools.rs` contains only the body of the module, with no `mod` around it:

```rust
pub fn hammer() -> &'static str {
    "hammer"
}
```

Paths do not change at all: it is still `workshop::tools::hammer()`, whether the module is between braces or in its own file. You decide the module tree with `mod`; files only say where each piece is written.

You will also see an older form: `src/workshop/mod.rs` instead of `src/workshop.rs`. It works the same, but today `workshop.rs` is preferred, so you do not end up with twenty tabs named `mod.rs`.

A common mistake: creating `src/tools.rs` and forgetting to write `mod tools;`. A file nobody declares with `mod` is **not part** of the program; the compiler does not even look at it.

## Mission

A question about files, some lines to put in order and a kitchen used through its re-exports.
