---
title: "async y .await"
summary: "Por qué existe la programación asíncrona, qué devuelve un async fn y quién ejecuta los futures."
zone: 10
order: 1
xp: 70
exercises: [async-quiz, async-fill, async-recipes]
---

Bienvenido a la Ciudadela Async. En el castillo aprendiste a hacer varias cosas a la vez con threads. Pero muchos programas pasan casi todo el tiempo **esperando**: a que llegue una respuesta por la red, a que se lea un archivo, a que pase un segundo. Un servidor web con diez mil clientes conectados no necesita diez mil núcleos trabajando: necesita **esperar** diez mil cosas a la vez sin gastar diez mil threads. Para eso existe la programación **asíncrona** (*async*).

## La idea: tareas que ceden el turno

Con threads, el sistema operativo reparte el tiempo: quita el procesador a un thread y se lo da a otro cuando quiere. Con async, las tareas son más educadas: trabajan hasta que tienen que esperar algo y entonces **ceden el turno** ellas mismas. Un solo thread puede ir saltando entre miles de tareas, avanzando la que esté lista. Cada tarea cuesta muy poca memoria, mucho menos que un thread.

En Rust, una tarea que puede esperar se representa con un **future**: un valor que *algún día* tendrá un resultado.

## `async fn` devuelve un future

Poner `async` delante de `fn` cambia lo que devuelve: en vez del resultado, devuelve un future que **producirá** ese resultado. Y dentro de un `async fn`, `.await` espera a otro future y te da su valor:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn heat_oven() -> u32 {
    180
}

async fn bake(bread: &str) -> String {
    let degrees = heat_oven().await;
    format!("{bread} horneado a {degrees} grados")
}

fn main() {
    let future = bake("pan de centeno");
    println!("{}", block_on(future));
}

// Un ejecutor mínimo. En la lección 3 lo entenderás línea a línea.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

Lo nuevo:

- `bake("pan de centeno")` **no hornea nada todavía**: solo crea el future, con todo lo necesario para hacerlo después.
- `.await` va **detrás**: `heat_oven().await`. Solo se puede usar dentro de un `async fn` (o un bloque `async`, que verás más adelante).
- `Future` es el trait de todos los futures. Su tipo de resultado se llama `F::Output`.

## Los futures son perezosos

Esto es lo más importante, y lo que más sorprende: un future **no hace nada hasta que alguien lo ejecuta**. Fíjate en el orden de los mensajes:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn sound_horn() -> &'static str {
    println!("2. ¡suena el cuerno!");
    "la puerta se abre"
}

fn main() {
    let horn = sound_horn();
    println!("1. el future existe, pero el cuerno aún no ha sonado");
    let result = block_on(horn);
    println!("3. {result}");
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

Primero se imprime el 1, aunque `sound_horn()` se llamó antes. El cuerpo de la función solo corre cuando `block_on` ejecuta el future. Si creas un future y nunca lo ejecutas ni haces `.await`, su código **nunca** corre; el compilador te avisa con `unused implementer of Future that must be used`.

## ¿Quién ejecuta los futures?

`main` no puede ser `async` por sí solo: alguien tiene que ejecutar el primer future. Ese alguien es un **ejecutor** (*executor* o *runtime*). La biblioteca estándar de Rust define el trait `Future`, pero **no trae ejecutor**: se elige uno según el programa. El más usado es **tokio**, que verás desde la lección 6.

Mientras tanto usaremos ese `block_on` de diez líneas: ejecuta un future hasta que termina. Es muy simple (y nada eficiente: pregunta sin parar si el future ya acabó), pero suficiente para entender el lenguaje sin depender de ningún crate.

## `.await` encadena, no paraleliza

Dentro de un `async fn`, cada `.await` espera a que termine lo anterior antes de seguir:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn gather(resource: &str, amount: u32) -> u32 {
    println!("recogiendo {amount} de {resource}");
    amount
}

async fn build_wall() -> u32 {
    let stone = gather("piedra", 30).await;
    let wood = gather("madera", 12).await;
    stone + wood
}

fn main() {
    println!("materiales: {}", block_on(build_wall())); // 42
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

Primero la piedra, después la madera. Para hacer varias esperas **a la vez** hay herramientas especiales (como `join`), que verás en las próximas lecciones. El código async se lee como código normal, de arriba abajo, y esa es buena parte de su gracia.

## Misión

Una pregunta, unos huecos con `async` y `.await` y el recetario de la ciudadela escrito con funciones async.
