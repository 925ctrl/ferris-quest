---
title: "Modules"
summary: "Organizing code into modules with mod, and reaching each item by its path."
zone: 8
order: 1
xp: 60
exercises: [mod-quiz, mod-fill, mod-garden]
---

Welcome to the Cargo Workshop. Until now all your code lived in a single file, with no order other than top to bottom. Real projects have hundreds of functions, structs and traits, and they need to be kept in labeled drawers. Those drawers are **modules**.

## `mod`: a labeled drawer

A module is declared with `mod` and a name, and inside it go functions, structs, enums, traits... or more modules:

```rust
mod workshop {
    pub fn welcome() -> String {
        String::from("Welcome to the workshop!")
    }
}

fn main() {
    println!("{}", workshop::welcome());
}
```

Two new things:

- To use `welcome` from outside the module we write its **path**: `workshop::welcome`. The parts of a path are separated with `::`, just like in `String::from` or `Vec::new`.
- The function has `pub`. Everything inside a module is **private** by default: without `pub`, `main` could not see it. The next lesson covers visibility in depth.

## Modules inside modules

Modules nest and form a tree. The root of that tree is the crate itself, and it is called `crate`:

```rust
mod workshop {
    pub mod tools {
        pub fn hammer() -> &'static str {
            "hammer"
        }
    }

    pub mod wood {
        pub fn plank() -> &'static str {
            "plank"
        }
    }
}

fn main() {
    // Absolute path: starts at the root, `crate`.
    println!("{}", crate::workshop::tools::hammer());
    // Relative path: starts where we are (here, the root).
    println!("{}", workshop::wood::plank());
}
```

The tree of this program is:

```text
crate
└── workshop
    ├── tools
    │   └── hammer
    └── wood
        └── plank
```

To reach `hammer` you walk the path `workshop` → `tools` → `hammer`, and **every module along the way** must be visible: that is why `tools` and `wood` have `pub` too.

## `self` and `super`

Inside a module, relative paths start at that module. Two words help you move around the tree:

- `self` is the current module.
- `super` is the parent module, like `..` for folders.

```rust
mod workshop {
    fn sharpen(tool: &str) -> String {
        format!("sharpened {tool}")
    }

    pub mod tools {
        pub fn saw() -> String {
            // `sharpen` is in the parent, `workshop`.
            super::sharpen("saw")
        }

        pub fn chisel() -> String {
            self::polish(super::sharpen("chisel"))
        }

        fn polish(tool: String) -> String {
            format!("{tool}, polished")
        }
    }
}

fn main() {
    println!("{}", workshop::tools::saw());
    println!("{}", workshop::tools::chisel());
}
```

Notice that `tools::saw` can call `sharpen` even though `sharpen` is not `pub`: a child module **does see** the private items of its ancestors. Private things are only hidden from the outside, never from the inside.

## Structs, enums and `impl` in modules

Anything fits in a module, and types are named by their path just like functions:

```rust
mod shop {
    #[derive(Debug)]
    pub enum Wood {
        Pine,
        Oak,
    }

    pub fn price(wood: &Wood) -> u32 {
        match wood {
            Wood::Pine => 5,
            Wood::Oak => 12,
        }
    }
}

fn main() {
    let order = vec![shop::Wood::Oak, shop::Wood::Pine];
    let total: u32 = order.iter().map(shop::price).sum();
    println!("{order:?} costs {total}"); // [Oak, Pine] costs 17
}
```

Inside `shop` we say `Wood::Pine`; from outside, `shop::Wood::Pine`.

## What are they for?

- **Organizing**: each idea in its drawer (`tools`, `wood`, `prices`...), and the module tree tells how the program is built.
- **Avoiding name clashes**: `tools::new` and `wood::new` can live side by side.
- **Hiding details**: what is not `pub` is only used on the inside, and you can change it without breaking anyone.

## Mission

A question, a path to complete and the workshop garden organized into modules.
