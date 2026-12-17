---
title: "Bucles for y rangos"
summary: "Recorrer rangos y arrays con for."
zone: 1
order: 10
xp: 60
exercises: [for-range-quiz, for-order-sum, for-count-even]
---

`for` es el bucle que más usarás en Rust. Recorre los elementos de algo, uno por uno, y termina solo.

## Rangos

Un **rango** es una secuencia de números:

- `1..4` va del 1 al 3 (el 4 **no** se incluye);
- `1..=4` va del 1 al 4 (con `=`, sí se incluye).

```rust
fn main() {
    for n in 1..=3 {
        println!("Ronda {n}");
    }
}
```

Para contar hacia atrás, añade `.rev()` (de *reverse*):

```rust
fn main() {
    for n in (1..=3).rev() {
        println!("{n}...");
    }
    println!("¡Despegue!");
}
```

## Recorrer un array

Con `for` puedes visitar cada elemento de un array sin preocuparte de los índices:

```rust
fn main() {
    let loot = [5, 12, 3];
    let mut total = 0;
    for coins in loot {
        total += coins;
    }
    println!("Botín total: {total}");
}
```

Así es imposible salirte del array por error. Con un índice sí puedes equivocarte, y Rust detiene el programa con un **panic** para no leer memoria que no es tuya:

```rust should_panic
fn main() {
    let loot = [5, 12, 3];
    let i = loot.len(); // 3: una posición más allá del final
    println!("{}", loot[i]);
}
```

El mensaje es `index out of bounds: the len is 3 but the index is 3` ("índice fuera de rango: la longitud es 3 pero el índice es 3").

## ¿Cuál uso?

- `for`: cuando sabes qué recorrer (un rango, un array). Es lo más habitual.
- `while`: cuando repites mientras se cumple una condición.
- `loop`: cuando no sabes cuándo vas a parar, o quieres devolver un valor con `break`.

## Misión

Completa los retos. Después te espera el jefe de la aldea.
