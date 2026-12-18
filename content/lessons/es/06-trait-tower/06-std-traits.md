---
title: "Traits de la biblioteca estándar"
summary: "derive, Display, Default y sumar tus tipos con Add."
zone: 6
order: 6
xp: 70
exercises: [std-quiz, std-fill, std-gold]
---

Ahora que sabes qué es un trait, muchas cosas que hacías "porque sí" cobran sentido. `#[derive(Debug)]`, `impl fmt::Display`, `sort()` o usar algo como clave de un `HashMap`: todo son traits.

## `derive`: implementaciones automáticas

`#[derive(...)]` le pide al compilador que escriba por ti la implementación de algunos traits. Estos son los más comunes:

- `Debug`: imprimir con `{:?}`.
- `Clone`: copiar con `.clone()`.
- `Copy`: copiar solo al asignar, como los números. Necesita `Clone`, y solo vale si todos los campos son `Copy` (un `String` no lo es).
- `PartialEq` y `Eq`: comparar con `==`.
- `PartialOrd` y `Ord`: comparar con `<` y `>`, y ordenar con `sort()`.
- `Hash`: poder ser clave de un `HashMap` (junto con `Eq`).
- `Default`: un valor "vacío" con `::default()`.

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Rank {
    Apprentice,
    Mage,
    Archmage,
}

fn main() {
    let mut ranks = vec![Rank::Archmage, Rank::Apprentice, Rank::Mage, Rank::Mage];
    ranks.sort();
    println!("{ranks:?}"); // [Apprentice, Mage, Mage, Archmage]

    let first = ranks[0]; // Copy: ranks sigue intacto
    println!("{}", first == Rank::Apprentice); // true

    let mut count = HashMap::new();
    for r in &ranks {
        *count.entry(*r).or_insert(0) += 1;
    }
    println!("{:?}", count.get(&Rank::Mage)); // Some(2)
}
```

En un enum, el orden derivado es el orden en que escribes las variantes. En un struct, se compara campo a campo, de arriba abajo.

¿Por qué hay `PartialEq` y `Eq`? Por los decimales: `f64::NAN == f64::NAN` es `false`, así que los `f64` solo son "parcialmente" comparables. Por eso no puedes hacer `sort()` de un `Vec<f64>` directamente.

## `Display`, ahora sí

En el Pantano de Errores implementaste `Display` siguiendo una receta. Ahora la puedes leer entera: `Display` es un trait con un método obligatorio, `fmt`. Cuando escribes `{}`, Rust llama a ese método. No se puede derivar, porque solo tú sabes cómo quieres que se vea tu tipo para una persona.

## `Default` y la sintaxis `..`

```rust
#[derive(Debug, Default)]
struct Settings {
    volume: u32,
    muted: bool,
    name: String,
}

fn main() {
    let basic = Settings::default();
    println!("{} {} '{}'", basic.volume, basic.muted, basic.name); // 0 false ''

    let custom = Settings { volume: 7, ..Default::default() };
    println!("{} {} '{}'", custom.volume, custom.muted, custom.name); // 7 false ''
}
```

El `Default` derivado pone cada campo a su valor por defecto: `0`, `false`, texto vacío, `Vec` vacío. Con `..Default::default()` das solo los campos que te importan y el resto se rellena.

## Operadores: el trait `Add`

`+` también es un trait: `std::ops::Add`. Si lo implementas, puedes sumar tus tipos:

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coins(u32);

impl Add for Coins {
    type Output = Coins;

    fn add(self, other: Coins) -> Coins {
        Coins(self.0 + other.0)
    }
}

fn main() {
    let total = Coins(3) + Coins(4);
    println!("{total:?}"); // Coins(7)
    println!("{}", total == Coins(7)); // true
}
```

`type Output = Coins;` es un **tipo asociado**: el trait deja que cada implementación diga qué tipo da la suma. Aquí, sumar dos `Coins` da otro `Coins`. Lo mismo existe para `-` (`Sub`), `*` (`Mul`) y los demás operadores.

## Misión

Una pregunta, dos huecos y una bolsa de oro que sabe sumarse.
