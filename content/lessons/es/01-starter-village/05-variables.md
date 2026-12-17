---
title: "Variables y mutabilidad"
summary: "let, mut, constantes y shadowing."
zone: 1
order: 5
xp: 50
exercises: [vars-mut-quiz, vars-fill-mut, vars-coins]
---

Una **variable** es un nombre para un valor. En Rust se crea con `let`:

```rust
fn main() {
    let coins = 10;
    println!("Tengo {coins} monedas");
}
```

Dentro de las llaves de `println!` puedes poner el nombre de una variable y Rust mostrará su valor.

## Inmutables por defecto

En Rust, una variable **no puede cambiar** una vez creada. Si lo intentas, el compilador te para:

```rust compile_fail=E0384
fn main() {
    let coins = 10;
    coins = 15;
    println!("{coins}");
}
```

El error dice `cannot assign twice to immutable variable` ("no se puede asignar dos veces a una variable inmutable"). Así Rust evita que un valor cambie sin que te des cuenta.

## `mut`: cuando sí quieres cambiarla

Si una variable debe cambiar, decláralo con `mut`:

```rust
fn main() {
    let mut coins = 10;
    println!("Antes: {coins}");
    coins = coins + 5;
    println!("Después: {coins}");
}
```

`coins = coins + 5` se lee "coins pasa a valer lo que valía más 5". También se puede escribir `coins += 5`.

## Constantes

Una **constante** nunca cambia y su tipo se escribe siempre. Por costumbre su nombre va en MAYÚSCULAS:

```rust
const MAX_LEVEL: u32 = 100;

fn main() {
    println!("El nivel máximo es {MAX_LEVEL}");
}
```

(`u32` es un tipo de número; los verás en la siguiente misión).

## Shadowing

Puedes crear una variable nueva con el mismo nombre que una anterior. La nueva "tapa" a la vieja: eso se llama **shadowing** (sombreado).

```rust
fn main() {
    let hp = 5;
    let hp = hp * 2;
    println!("Puntos de vida: {hp}");
}
```

No es lo mismo que `mut`: con `let` creas una variable nueva cada vez.

## Misión

Supera los tres retos. En el último, el código no compila: arréglalo.
