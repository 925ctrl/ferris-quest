---
title: "¿Dónde viven los datos?"
summary: "Por qué Rust necesita el ownership: el stack, el heap y la memoria."
zone: 2
order: 1
xp: 40
exercises: [memory-why-quiz, stack-heap-quiz]
---

Bienvenida, bienvenido al Bosque del Ownership. Aquí vive la idea que hace a Rust distinto de casi cualquier otro lenguaje. Antes de verla, hay que entender un problema: **la memoria**.

## El problema de la memoria

Mientras un programa se ejecuta, guarda sus datos en la memoria del ordenador. Esa memoria hay que pedirla y, cuando ya no se usa, devolverla. Los lenguajes lo resuelven de tres formas:

- **Recolector de basura** (*garbage collector*, en Java, Python, JavaScript, Go…): un proceso que se ejecuta de vez en cuando, busca la memoria que ya nadie usa y la libera. Es cómodo, pero consume recursos mientras el programa corre.
- **A mano** (C, C++): el programador pide y libera la memoria. Es rápido, pero un descuido provoca fallos graves: liberar dos veces, usar memoria ya liberada u olvidarse de liberarla.
- **Ownership** (Rust): un conjunto de reglas que el **compilador** comprueba. Si las cumples, la memoria se libera sola y en el momento justo. Si no, el programa no compila. No hay recolector y no cuesta nada al ejecutar.

El ownership (propiedad) es el tema de toda esta zona. Primero, dos lugares donde viven los datos.

## El stack

El **stack** (pila) funciona como una pila de platos: el último que pones es el primero que quitas. Es muy rápido, pero solo admite datos cuyo **tamaño se conoce al compilar**: un `i32` siempre ocupa 4 bytes, un `bool` 1 byte, un `[u8; 3]` 3 bytes.

Cuando llamas a una función, sus variables se apilan; cuando termina, se quitan de golpe.

## El heap

El **heap** (montón) es para datos cuyo tamaño no se conoce al compilar o que pueden crecer, como un texto que el usuario escribe. Pedir memoria en el heap es más lento: el sistema busca un hueco libre lo bastante grande y te devuelve su dirección, un **puntero**. El puntero sí tiene tamaño fijo, así que se guarda en el stack.

`String` es un texto que puede crecer, así que sus letras viven en el heap:

```rust
fn main() {
    let level = 7; // un i32: tamaño fijo, vive en el stack
    let mut name = String::from("Ferris"); // las letras viven en el heap
    name.push_str(" el cangrejo"); // el texto crece
    println!("{name} está en el nivel {level}");
}
```

En memoria queda así:

```text
   stack                          heap
┌────────────────┐
│ level: 7       │
├────────────────┤          ┌──────────────────────┐
│ name: puntero ─┼────────► │ Ferris el cangrejo   │
│       longitud │          └──────────────────────┘
│       capacidad│
└────────────────┘
```

La pregunta clave es: ¿**quién** devuelve la memoria del heap cuando `name` ya no se usa, y **cuándo**? En Rust la respuesta la dan las reglas del ownership, que verás en las próximas misiones.

## Misión

Dos preguntas para comprobar que tienes clara la idea.
