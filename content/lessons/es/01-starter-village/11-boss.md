---
title: "El Guardián de la Aldea"
summary: "Jefe final: un conversor de temperatura y el clásico FizzBuzz."
zone: 1
order: 11
xp: 150
boss: true
exercises: [boss-celsius, boss-fizzbuzz]
---

El Guardián de la Aldea bloquea el puente hacia el Bosque del Ownership. Para pasar tienes que superar sus dos pruebas, usando todo lo que has aprendido: funciones, tipos, `if` y bucles.

## Prueba 1: el termómetro mágico

El Guardián mide la temperatura en grados Fahrenheit, pero tú piensas en Celsius. La fórmula es:

```text
celsius = (fahrenheit - 32) × 5 / 9
```

Escribe la función que hace la conversión. Recuerda que los decimales importan: usa `f64` y escribe los números con punto (`32.0`, `5.0`, `9.0`).

## Prueba 2: FizzBuzz

Un clásico de las entrevistas de programación. Para un número `n`:

- si es divisible por 3 **y** por 5, la respuesta es `"FizzBuzz"`;
- si solo es divisible por 3, `"Fizz"`;
- si solo es divisible por 5, `"Buzz"`;
- en otro caso, el propio número como texto: `"7"`.

Aquí necesitas dos cosas nuevas, muy cortas.

**Devolver un `String`.** Un texto entre comillas, como `"Fizz"`, es un `&str`. Para convertirlo en un `String` (un texto que la función puede devolver y que puede crecer) usa `String::from("Fizz")`.

**Convertir un número en texto.** Usa `.to_string()`:

```rust
fn main() {
    let label = String::from("Fizz");
    let n = 7;
    let text = n.to_string();
    println!("{label} {text}");
}
```

Y una pista que vale oro: el orden de los `if` importa. Si preguntas primero "¿es divisible por 3?", el 15 nunca llegará a ser `"FizzBuzz"`.

Supera las dos pruebas para conseguir la insignia de la zona.
