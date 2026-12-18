---
title: "La API entry"
summary: "Contar y agrupar con entry y or_insert."
zone: 4
order: 6
xp: 70
exercises: [entry-quiz, entry-fill-count, entry-tally]
---

Un uso clásico de `HashMap` es **contar**: cuántas veces se vendió cada fruta, cuántas veces aparece cada palabra. La idea es siempre la misma: si la clave no está, empieza en 0; si está, súmale 1.

Con lo que ya sabes, quedaría así:

```rust
use std::collections::HashMap;

fn main() {
    let sales = ["uva", "kiwi", "uva", "uva"];
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for fruit in sales {
        let current = counts.get(fruit).copied().unwrap_or(0);
        counts.insert(fruit, current + 1);
    }
    println!("{:?}", counts.get("uva")); // Some(3)
}
```

Funciona, pero busca la clave dos veces (una en `get` y otra en `insert`) y se lee regular.

## `entry` y `or_insert`

`entry(clave)` mira el hueco de esa clave, esté ocupado o no. Y `or_insert(valor)` dice "si está vacío, pon este valor". Lo mejor: devuelve una **referencia mutable** (`&mut`) al valor que queda en el mapa, sea el que ya estaba o el que acabas de poner.

```rust
use std::collections::HashMap;

fn main() {
    let sales = ["uva", "kiwi", "uva", "uva"];
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for fruit in sales {
        let count = counts.entry(fruit).or_insert(0);
        *count += 1;
    }
    println!("{:?}", counts.get("uva")); // Some(3)
    println!("{:?}", counts.get("kiwi")); // Some(1)
}
```

`count` es un `&mut u32`, así que con `*count += 1` cambias el número que está dentro del mapa. Es tan habitual que suele escribirse en una línea:

```rust
use std::collections::HashMap;

fn main() {
    let mut counts = HashMap::new();
    for word in "a b a c a".split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("{:?}", counts.get("a")); // Some(3)
}
```

## Insertar solo si falta

`or_insert` no toca un valor que ya existe. Eso sirve para "guarda el primero que llegue":

```rust
use std::collections::HashMap;

fn main() {
    let mut first_buyer = HashMap::new();
    first_buyer.entry("melón").or_insert("Ana");
    first_buyer.entry("melón").or_insert("Luis");
    println!("{:?}", first_buyer.get("melón")); // Some("Ana")
}
```

## Agrupar en listas

El valor puede ser cualquier cosa, también un `Vec`. Así se agrupan elementos por una clave:

```rust
use std::collections::HashMap;

fn main() {
    let stalls = [("fruta", "pera"), ("pan", "baguette"), ("fruta", "uva")];
    let mut by_kind: HashMap<&str, Vec<&str>> = HashMap::new();
    for (kind, item) in stalls {
        by_kind.entry(kind).or_insert(Vec::new()).push(item);
    }
    println!("{:?}", by_kind.get("fruta")); // Some(["pera", "uva"])
}
```

`or_insert(Vec::new())` da un `&mut Vec`, y sobre él llamas a `push` directamente.

## Misión

Una pregunta, un hueco y el recuento de las ventas del día.
