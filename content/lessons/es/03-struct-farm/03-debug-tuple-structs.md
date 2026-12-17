---
title: "Debug y tuple structs"
summary: "Imprimir un struct con {:?}, derive y structs sin nombres de campo."
zone: 3
order: 3
xp: 50
exercises: [debug-quiz, debug-fill-derive, tuple-struct-area]
---

Si intentas imprimir un struct entero con `{}`, no compila: Rust no sabe cómo quieres mostrarlo.

```rust compile_fail=E0277
struct Cow {
    name: String,
    milk: u32,
}

fn main() {
    let cow = Cow { name: String::from("Lola"), milk: 8 };
    println!("{cow}");
}
```

## `#[derive(Debug)]` y `{:?}`

Para depurar existe un formato pensado para programadores, `{:?}`. Un struct lo puede usar si se lo pides con `#[derive(Debug)]` encima de su definición:

```rust
#[derive(Debug)]
struct Cow {
    name: String,
    milk: u32,
}

fn main() {
    let cow = Cow { name: String::from("Lola"), milk: 8 };
    println!("{cow:?}");
    println!("{cow:#?}");
    println!("{} da {} litros", cow.name, cow.milk);
}
```

La primera línea imprime `Cow { name: "Lola", milk: 8 }`. Con `{:#?}` sale lo mismo pero en varias líneas, más fácil de leer en structs grandes.

`derive` le pide al compilador que **escriba el código por ti**. `Debug` es uno de los rasgos (*traits*) que se pueden derivar; en la Torre de los Traits verás qué es un trait de verdad. Por ahora, otros dos útiles:

- `Clone`: permite hacer `.clone()` de tu struct.
- `PartialEq`: permite comparar dos instancias con `==`.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Cow {
    name: String,
    milk: u32,
}

fn main() {
    let lola = Cow { name: String::from("Lola"), milk: 8 };
    let copy = lola.clone();
    println!("¿Iguales? {}", lola == copy);
}
```

## Tuple structs

A veces los campos no necesitan nombre. Un **tuple struct** es como una tupla con nombre propio:

```rust
#[derive(Debug)]
struct Point(i32, i32);

struct Meters(u32);

fn main() {
    let gate = Point(3, 7);
    let fence = Meters(40);
    println!("Puerta en x={}, y={}", gate.0, gate.1);
    println!("{gate:?}");
    println!("Valla de {} metros", fence.0);
}
```

¿Para qué sirve `Meters(u32)` si ya existe `u32`? Para que el compilador **no los confunda**. Una función que pide `Meters` no acepta un `u32` suelto que quizá eran litros:

```rust compile_fail=E0308
struct Meters(u32);

fn fence_cost(length: Meters) -> u32 {
    length.0 * 2
}

fn main() {
    let liters: u32 = 40;
    println!("{}", fence_cost(liters));
}
```

Este truco se llama *newtype*, y lo verás mucho en Rust.

## Misión

Una pregunta, un `derive` que falta y un rectángulo de tierra hecho con un tuple struct.
