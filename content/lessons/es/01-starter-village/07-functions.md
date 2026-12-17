---
title: "Funciones"
summary: "Parámetros, valores de retorno, y la diferencia entre expresiones e instrucciones."
zone: 1
order: 7
xp: 60
exercises: [fn-semicolon-quiz, fn-fill-signature, fn-damage]
---

Ya conoces `main`. Puedes crear tus propias funciones con `fn` para dar nombre a un trozo de código y reutilizarlo:

```rust
fn greet_player() {
    println!("¡Hola, aventurero!");
}

fn main() {
    greet_player();
    greet_player();
}
```

Por costumbre, los nombres de funciones y variables en Rust van en `snake_case`: minúsculas y palabras separadas por `_`.

## Parámetros

Una función puede recibir datos. Cada **parámetro** lleva su tipo, siempre:

```rust
fn show_hp(name: &str, hp: i32) {
    println!("{name} tiene {hp} puntos de vida");
}

fn main() {
    show_hp("Ferris", 12);
}
```

`&str` es el tipo de un texto entre comillas. Lo conocerás a fondo en el Bosque del Ownership.

## Devolver un valor

Después de `->` se escribe el tipo que devuelve la función. La **última expresión**, sin `;`, es el valor devuelto:

```rust
fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    let result = double(21);
    println!("{result}");
}
```

## Expresiones e instrucciones

- Una **expresión** produce un valor: `5`, `n * 2`, `double(3)`.
- Una **instrucción** hace algo y no produce valor: `let x = 5;`.

Poner `;` al final convierte una expresión en instrucción. Por eso, si escribes `n * 2;` la función ya no devuelve nada y Rust protesta:

```rust compile_fail=E0308
fn double(n: i32) -> i32 {
    n * 2;
}

fn main() {
    println!("{}", double(21));
}
```

El error `mismatched types` ("tipos que no coinciden") dice que esperaba un `i32` y encontró `()`, el "valor vacío". El compilador incluso sugiere: *remove this semicolon* ("quita este punto y coma").

También existe `return`, para salir antes de tiempo: `return n * 2;`. Pero en Rust lo habitual es dejar la última expresión sin `;`.

## Misión

El último reto es una fórmula de daño para el sistema de combate.
