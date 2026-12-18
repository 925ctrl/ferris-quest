---
title: "join!, select! y timeouts"
summary: "Esperar varias cosas a la vez, quedarse con la primera que termine, poner límite de tiempo y cancelar."
zone: 10
order: 7
xp: 80
exercises: [select-quiz, select-fill, race-futures]
---

Con `tokio::spawn` lanzas tareas independientes. Pero muchas veces, dentro de una misma tarea, quieres combinar esperas: hacer dos peticiones a la vez, quedarte con la que conteste antes o rendirte si algo tarda demasiado. tokio trae macros para cada caso.

## `join!`: todas a la vez

`tokio::join!` espera varios futures **a la vez** dentro de la misma tarea, como el `join2` que escribiste, y devuelve una tupla con todos los resultados:

```rust
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn scout(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{name} vuelve")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b, c) = tokio::join!(scout("Ana", 30), scout("Leo", 20), scout("Mía", 10));
    println!("{a}, {b}, {c}");
    println!("en unos 30 ms, no 60: {} ms", start.elapsed().as_millis());
}
```

Si los futures devuelven `Result`, `tokio::try_join!` hace lo mismo pero se para en el primer `Err`, como el operador `?`.

## `select!`: la primera que termine

`tokio::select!` espera varios futures y se queda con **el primero** que termina. Cada rama tiene la forma `patrón = future => código`:

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn courier(name: &str, ms: u64) -> &str {
    sleep(Duration::from_millis(ms)).await;
    name
}

#[tokio::main]
async fn main() {
    let winner = tokio::select! {
        first = courier("paloma", 40) => format!("llegó primero la {first}"),
        first = courier("halcón", 10) => format!("llegó primero el {first}"),
    };
    println!("{winner}"); // llegó primero el halcón
}
```

¿Y qué pasa con la paloma? Su future **se suelta** (`drop`) en cuanto gana el halcón. Nunca termina su viaje.

## Cancelar es soltar

Esta es una idea clave de async en Rust: **cancelar un future es simplemente dejar de hacerle `poll` y soltarlo**. Como un future solo avanza cuando alguien le hace `poll`, si nadie lo hace, se queda parado en su último `.await` para siempre, y al soltarlo se liberan sus datos. El código que venía después de ese `.await` **no llega a ejecutarse**.

Es muy cómodo, pero obliga a pensar: si un future se cancela a mitad (por ejemplo, entre «sacar dinero de una cuenta» y «meterlo en la otra»), el trabajo queda a medias. Por eso se dice que un future es *cancel-safe* cuando cancelarlo en cualquier `.await` no deja nada roto.

## `timeout`: con límite de tiempo

`tokio::time::timeout` envuelve un future y le pone un plazo. Devuelve `Ok(resultado)` si termina a tiempo, o `Err` si se acaba el plazo; en ese caso, el future se cancela:

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn slow_bridge() -> &'static str {
    sleep(Duration::from_millis(200)).await;
    "el puente baja"
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(20), slow_bridge()).await {
        Ok(message) => println!("{message}"),
        Err(_) => println!("demasiado lento: nos vamos por el río"),
    }
}
```

Es la misma idea que `select!` entre el future y un `sleep`, ya empaquetada.

## `select!` en un bucle

Un patrón muy común: un bucle que atiende lo primero que llegue, con un reloj que marca el ritmo. `tokio::time::interval` da un tic cada cierto tiempo:

```rust
use std::time::Duration;
use tokio::time::{interval, sleep};

#[tokio::main]
async fn main() {
    let mut clock = interval(Duration::from_millis(10));
    let alarm = sleep(Duration::from_millis(45));
    tokio::pin!(alarm); // para poder esperarla varias veces desde el bucle

    let mut ticks = 0;
    loop {
        tokio::select! {
            _ = clock.tick() => ticks += 1,
            _ = &mut alarm => break,
        }
    }
    println!("tics del reloj antes de la alarma: {ticks}");
}
```

`alarm` se crea una sola vez, antes del bucle, y en cada vuelta se espera por referencia (`&mut alarm`). Para eso hay que fijarla con `tokio::pin!`, el mismo `pin!` que ya conoces. Si escribieras `sleep(...)` dentro del `select!`, se crearía un temporizador nuevo en cada vuelta y la alarma no sonaría nunca.

## Misión

Una pregunta, un `select!` por completar y tus propias versiones de `race` y de un límite de turnos, escritas a mano con `poll`.
