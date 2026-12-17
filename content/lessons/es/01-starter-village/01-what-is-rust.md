---
title: "¿Qué es Rust?"
summary: "Un lenguaje rápido y seguro, y por qué el compilador es tu mejor aliado."
zone: 1
order: 1
xp: 30
exercises: [rust-why-quiz, rust-compiler-quiz]
---

¡Te doy la bienvenida a la Aldea Inicial! Soy Ferris, el cangrejo mascota de Rust, y te voy a acompañar en este viaje.

**Rust** es un lenguaje de programación. Con él puedes escribir programas de línea de comandos, servidores web, videojuegos, sistemas operativos o código que corre en un microcontrolador.

## Rápido y seguro a la vez

Durante décadas había que elegir:

- lenguajes **rápidos** como C o C++, donde un pequeño despiste con la memoria puede hacer que el programa falle o tenga un agujero de seguridad;
- lenguajes **cómodos** como Python o JavaScript, más seguros, pero más lentos porque un *garbage collector* (recolector de basura) limpia la memoria mientras el programa corre.

Rust ofrece las dos cosas: es tan rápido como C y aun así evita los errores de memoria. ¿Cómo? Con un sistema de reglas llamado **ownership** (propiedad) que el compilador revisa *antes* de que tu programa se ejecute. Lo descubrirás en la zona 2, el Bosque del Ownership.

## El compilador

Rust es un lenguaje **compilado**: escribes el código en archivos `.rs` y el **compilador** (`rustc`) los traduce a un programa que tu ordenador ejecuta directamente.

```rust
fn main() {
    println!("Rust compila este programa antes de ejecutarlo.");
}
```

El compilador de Rust es estricto, pero también muy amable: cuando algo está mal, te dice qué, dónde y, muchas veces, cómo arreglarlo. Durante el curso vas a leer muchos mensajes de error. No son un castigo: son pistas.

## Cómo funciona esta aventura

- El mapa del mundo tiene 12 zonas. Cada zona es un camino de **misiones** (lecciones) que termina en un **jefe**.
- Cada misión tiene retos. Al superarlos ganas XP y monedas.
- Los retos de código se ejecutan de verdad en el Rust Playground, sin instalar nada.

## Misión

Responde a las dos preguntas de abajo para completar tu primera misión.
