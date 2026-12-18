---
title: "Funciones genéricas"
summary: "Una función para muchos tipos con <T> y un primer trait bound."
zone: 6
order: 1
xp: 60
exercises: [gen-quiz, gen-fill, gen-tools]
---

Bienvenido a la Torre de los Traits. Cada piso guarda una idea para escribir código que sirva para **muchos tipos** sin repetirlo. Empezamos por abajo: los genéricos.

## El problema: código repetido

Quieres el mayor número de una lista y la última letra en orden alfabético. Con lo que sabes, escribes dos funciones casi iguales:

```rust
fn largest_number(list: &[i32]) -> &i32 {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_letter(list: &[char]) -> &char {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest_number(&[34, 50, 25]));
    println!("{}", largest_letter(&['t', 'o', 'r', 'r', 'e']));
}
```

Lo único que cambia es el tipo. Si mañana necesitas lo mismo para `f64` o `&str`, tocaría otra copia.

## `<T>`: un tipo de relleno

Un **genérico** es un nombre que ocupa el lugar de un tipo. Se declara entre `<>` después del nombre de la función, y luego se usa como cualquier tipo. Por costumbre se llama `T`:

```rust compile_fail=E0369
fn largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest(&[34, 50, 25]));
}
```

Casi. El compilador se queja: `>` no se puede usar con `T`. Tiene razón: `T` podría ser **cualquier** tipo, también uno que no se puede comparar, como un struct tuyo. Rust no deja usar algo que quizá no exista.

## Trait bounds: poner condiciones a `T`

Hay que decir "`T` puede ser cualquier tipo, **siempre que** se pueda comparar con `<` y `>`". Esa capacidad tiene nombre: el trait `PartialOrd`. Se escribe `T: PartialOrd`, y se llama **trait bound**:

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest(&[34, 50, 25])); // 50
    println!("{}", largest(&['t', 'o', 'r', 'r', 'e'])); // t
    println!("{}", largest(&[1.5, 0.2])); // 1.5
    println!("{}", largest(&["rana", "sapo", "garza"])); // sapo
}
```

Una sola función, cuatro tipos. Rust genera por dentro una versión para cada tipo que usas, así que es igual de rápido que haber escrito las copias a mano.

Otros traits que necesitarás a menudo como bound:

- `PartialEq`: se puede comparar con `==` y `!=`.
- `Clone`: se puede copiar con `.clone()`.
- `Copy`: se copia solo, como los números.

Verás qué es exactamente un trait en las próximas lecciones.

## Varios genéricos y genéricos sin condiciones

Si la función no hace nada con los valores salvo moverlos, no necesita bounds. Y puede haber más de un genérico:

```rust
fn swap<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

fn main() {
    println!("{:?}", swap((1, "uno"))); // ("uno", 1)
    println!("{:?}", swap(('x', 2.5))); // (2.5, 'x')
}
```

`A` y `B` pueden ser tipos distintos o el mismo. Como `swap` solo los cambia de sitio, cualquier tipo vale.

## Misión

Una pregunta, un hueco y tres herramientas genéricas para la torre.
