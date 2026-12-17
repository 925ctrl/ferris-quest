---
title: "Referencias mutables"
summary: "&mut y la regla de oro: un escritor o muchos lectores."
zone: 2
order: 7
xp: 70
exercises: [mut-ref-quiz, mut-ref-fill, mut-ref-level-up]
---

Para que una función pueda **cambiar** un valor prestado, usa una referencia mutable: `&mut`.

```rust
fn add_power(text: &mut String) {
    text.push_str("!!!");
}

fn main() {
    let mut spell = String::from("Bola de fuego");
    add_power(&mut spell);
    println!("{spell}");
}
```

Hacen falta tres `mut`: la variable (`let mut spell`), el préstamo (`&mut spell`) y el tipo del parámetro (`&mut String`).

## Cambiar un número prestado

Con un número prestado, para leer o escribir el valor al que apunta la referencia se usa `*` (*desreferenciar*):

```rust
fn take_damage(hp: &mut i32, damage: i32) {
    *hp -= damage;
}

fn main() {
    let mut hp = 100;
    take_damage(&mut hp, 30);
    println!("Te quedan {hp} puntos de vida");
}
```

`*hp -= damage` significa "al valor al que apunta `hp`, réstale `damage`". Con métodos como `push_str` no hace falta `*`: Rust lo pone solo.

## La regla de oro del borrowing

En cada momento puedes tener **una** de estas dos cosas, nunca las dos:

- **muchas** referencias de solo lectura (`&`), o
- **una única** referencia mutable (`&mut`).

Dos `&mut` a la vez no compilan:

```rust compile_fail=E0499
fn main() {
    let mut name = String::from("Ferris");
    let a = &mut name;
    let b = &mut name;
    a.push('!');
    b.push('?');
}
```

Ni tampoco leer mientras alguien escribe:

```rust compile_fail=E0502
fn main() {
    let mut name = String::from("Ferris");
    let reader = &name;
    let writer = &mut name;
    writer.push('!');
    println!("{reader}");
}
```

¿Por qué tan estricto? Si alguien pudiera cambiar un valor mientras otro lo lee, el lector podría ver datos a medio cambiar, o apuntar a memoria que ya se movió. Este fallo se llama **data race** (carrera de datos) y en otros lenguajes es de los más difíciles de encontrar. Rust lo impide al compilar.

## Un préstamo dura hasta su último uso

Un préstamo no dura hasta la `}`, sino hasta la **última vez que se usa**. Este código sí compila, porque `reader` ya no se usa cuando empieza `writer`:

```rust
fn main() {
    let mut name = String::from("Ferris");
    let reader = &name;
    println!("Leo: {reader}");
    let writer = &mut name;
    writer.push('!');
    println!("Ahora: {name}");
}
```

## Misión

Una pregunta, un hueco y una función que sube de nivel a tu personaje a través de una referencia mutable.
