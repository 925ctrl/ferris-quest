---
title: "fold, reduce y compañía"
summary: "Consumir un iterador: fold, reduce, max_by_key, partition y collect a otros tipos."
zone: 7
order: 5
xp: 70
exercises: [fold-quiz, fold-fill, fold-catch]
---

Los adaptadores dan otro iterador; los **consumidores** recorren el iterador hasta el final y dan un resultado. Ya conoces `sum`, `count`, `max`, `collect`, `any` y `find`. Aquí van los que te faltan para no tener que escribir más bucles a mano.

## `fold`: el consumidor universal

`fold` lleva un **acumulador**: empieza con un valor inicial y, para cada elemento, una closure calcula el nuevo acumulador a partir del anterior y del elemento:

```rust
fn main() {
    let catches = [3, 5, 2];
    let total = catches.iter().fold(0, |acc, x| acc + x);
    println!("{total}"); // 10

    let words = ["río", "cascada", "lago"];
    let longest = words.iter().fold("", |best, w| if w.len() > best.len() { w } else { best });
    println!("{longest}"); // cascada
}
```

Paso a paso en la suma: `acc` empieza en `0`; con `3` pasa a `3`; con `5`, a `8`; con `2`, a `10`. Casi cualquier bucle que acumula algo se puede escribir con `fold`.

## `reduce`: fold sin valor inicial

`reduce` usa el primer elemento como acumulador inicial. Como la lista puede estar vacía, devuelve un `Option`:

```rust
fn main() {
    let depths = [4, 9, 2];
    let deepest = depths.iter().copied().reduce(|a, b| a.max(b));
    println!("{deepest:?}"); // Some(9)

    let empty: [u32; 0] = [];
    println!("{:?}", empty.iter().copied().reduce(|a, b| a.max(b))); // None
}
```

## El mayor según algo: `max_by_key`, `min_by_key`, `max_by`

```rust
struct Fish {
    kind: String,
    weight: f64,
}

fn main() {
    let catch = vec![
        Fish { kind: String::from("trucha"), weight: 1.5 },
        Fish { kind: String::from("carpa"), weight: 3.2 },
        Fish { kind: String::from("anguila"), weight: 0.8 },
    ];

    let longest_name = catch.iter().max_by_key(|f| f.kind.len()).unwrap();
    println!("{}", longest_name.kind); // anguila

    let heaviest = catch.iter().max_by(|a, b| a.weight.total_cmp(&b.weight)).unwrap();
    println!("{} {}", heaviest.kind, heaviest.weight); // carpa 3.2
}
```

- `max_by_key(|x| clave)` compara por la clave que devuelve la closure. La clave tiene que ser ordenable con `Ord`, así que no vale un `f64`.
- Para `f64` usa `max_by`, que recibe dos elementos y los compara. `total_cmp` compara dos `f64` dando un orden total.
- Si hay empate, `max_by_key` y `max_by` dan el **último** de los mayores, y `min_by_key` y `min_by`, el **primero** de los menores.

## Partir en dos: `partition`

`partition` reparte los elementos en dos colecciones según una condición:

```rust
fn main() {
    let catches = [3, 12, 7, 1, 15];
    let (keep, release): (Vec<u32>, Vec<u32>) = catches.iter().partition(|&&c| c >= 5);
    println!("{keep:?} {release:?}"); // [12, 7, 15] [3, 1]
}
```

## `collect` a otras cosas

`collect` no solo construye `Vec`s. Según el tipo que pidas, construye un `String`, un `HashMap` o, como viste en el Pantano, un `Result`:

```rust
use std::collections::HashMap;

fn main() {
    let shout: String = "croac".chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("{shout}"); // CROAC

    let names = ["Ana", "Leo"];
    let fish = [3, 5];
    let by_name: HashMap<&str, u32> = names.iter().copied().zip(fish.iter().copied()).collect();
    println!("{:?}", by_name.get("Leo")); // Some(5)
}
```

Un iterador de parejas `(clave, valor)` se colecciona directamente en un `HashMap`.

## Misión

Una pregunta, dos huecos y el informe de la pesca del día.
