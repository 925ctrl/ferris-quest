---
title: "String y &str"
summary: "Los dos tipos de texto de Rust: uno que crece y uno prestado."
zone: 2
order: 2
xp: 50
exercises: [string-kind-quiz, string-fill-push, string-shout]
---

Rust tiene dos tipos de texto principales. Los vas a ver en todas partes, y son perfectos para entender el ownership.

## `&str`: el texto fijo

Un texto entre comillas, como `"Ferris"`, es un `&str`. Sus letras están guardadas dentro del propio programa y **no pueden cambiar**. Es rápido y cómodo, pero fijo.

```rust
fn main() {
    let zone: &str = "Bosque del Ownership";
    println!("Estás en el {zone}");
}
```

## `String`: el texto que crece

Un `String` guarda sus letras en el heap, así que puede crecer y cambiar. Hay varias formas de crear uno:

```rust
fn main() {
    let a = String::from("espada");
    let b = "escudo".to_string();
    let c = String::new(); // vacío
    println!("{a}, {b} y [{c}]");
}
```

Para añadirle texto se usan `push_str` (un texto) y `push` (un solo `char`). La variable tiene que ser `mut`:

```rust
fn main() {
    let mut log = String::new();
    log.push_str("Has encontrado");
    log.push(' ');
    log.push_str("una poción");
    log.push('!');
    println!("{log}");
}
```

## Métodos útiles

- `len()`: la longitud en **bytes** (no en letras: `"ñ"` ocupa 2 bytes).
- `is_empty()`: `true` si no tiene nada.
- `to_uppercase()` y `to_lowercase()`: devuelven un `String` nuevo en mayúsculas o minúsculas.

```rust
fn main() {
    let name = String::from("Ferris");
    let loud = name.to_uppercase();
    println!("{loud} tiene {} bytes", name.len());
    println!("¿Vacío? {}", name.is_empty());
}
```

Y ya conoces `format!`, que crea un `String` nuevo a partir de otros textos.

## ¿Cuál uso?

- `&str` para textos fijos y para **leer** un texto que es de otro (lo verás en las referencias).
- `String` cuando el texto es **tuyo** y tiene que crecer o cambiar.

El `&` de `&str` no es casualidad: significa "prestado". Lo entenderás del todo dentro de unas misiones.

## Misión

Tres retos. En el último, tu función recibe un `&str` y devuelve un `String` nuevo.
