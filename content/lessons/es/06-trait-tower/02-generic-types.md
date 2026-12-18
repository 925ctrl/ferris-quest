---
title: "Structs y enums genéricos"
summary: "Tipos con <T> dentro, impl<T> y métodos solo para algunos tipos."
zone: 6
order: 2
xp: 60
exercises: [gtype-quiz, gtype-fill, gtype-stack]
---

Los genéricos no son solo para funciones. Un struct o un enum también pueden tener un tipo de relleno. De hecho, llevas zonas usándolos: `Vec<T>`, `Option<T>`, `Result<T, E>` y `HashMap<K, V>` son genéricos.

## Structs genéricos

```rust
struct Pair<T> {
    left: T,
    right: T,
}

fn main() {
    let coins = Pair { left: 3, right: 8 };
    let names = Pair { left: "Ferris", right: "Corro" };
    println!("{} + {} = {}", coins.left, coins.right, coins.left + coins.right);
    println!("{} y {}", names.left, names.right);
}
```

`Pair<T>` dice que los dos campos son del **mismo** tipo `T`. Por eso `Pair { left: 3, right: "ocho" }` no compilaría. Si quieres permitir tipos distintos, usa dos genéricos:

```rust
struct Labeled<T, U> {
    label: T,
    value: U,
}

fn main() {
    let a = Labeled { label: "altura", value: 12.5 };
    let b = Labeled { label: 7, value: 'x' };
    println!("{}: {}", a.label, a.value);
    println!("{}: {}", b.label, b.value);
}
```

## Métodos: `impl<T>`

Para dar métodos a un tipo genérico, el `impl` también declara el genérico:

```rust
struct Pair<T> {
    left: T,
    right: T,
}

impl<T> Pair<T> {
    fn new(left: T, right: T) -> Self {
        Pair { left, right }
    }

    fn swap(self) -> Pair<T> {
        Pair { left: self.right, right: self.left }
    }
}

fn main() {
    let p = Pair::new(1, 2).swap();
    println!("{} {}", p.left, p.right); // 2 1
}
```

Se lee "para cualquier `T`, `Pair<T>` tiene estos métodos". El primer `<T>` declara el genérico y el segundo lo usa.

## Métodos con condiciones

Algunos métodos solo tienen sentido si `T` sabe hacer algo. Pon el bound en el `impl` y esos métodos solo existirán para los tipos que lo cumplan:

```rust
struct Pair<T> {
    left: T,
    right: T,
}

impl<T: PartialOrd> Pair<T> {
    fn largest(&self) -> &T {
        if self.left >= self.right { &self.left } else { &self.right }
    }
}

impl Pair<f64> {
    fn average(&self) -> f64 {
        (self.left + self.right) / 2.0
    }
}

fn main() {
    let p = Pair { left: 3.0, right: 8.0 };
    println!("{} {}", p.largest(), p.average()); // 8 5.5
    let words = Pair { left: "rana", right: "garza" };
    println!("{}", words.largest()); // rana
}
```

`impl Pair<f64>` (sin `<T>`) da métodos **solo** a `Pair<f64>`: `words.average()` no existe, porque no tendría sentido hacer la media de dos textos.

## Enums genéricos

Ahora puedes leer la definición de `Option` y `Result` sin misterio:

```rust
pub enum Option<T> {
    Some(T),
    None,
}

pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Un `Option<u32>` es un `Option` donde `T` es `u32`. `Result<u32, String>` usa `T = u32` y `E = String`. Y puedes hacer los tuyos:

```rust
#[derive(Debug)]
enum Chest<T> {
    Locked,
    Open(T),
}

fn main() {
    let gold: Chest<u32> = Chest::Open(50);
    let empty: Chest<&str> = Chest::Locked;
    println!("{gold:?} {empty:?}");
}
```

## Misión

Una pregunta, un hueco y una pila genérica para guardar lo que sea.
