---
title: "tokio"
summary: "El ejecutor más usado de Rust: #[tokio::main], tokio::spawn, JoinHandle y tokio::time::sleep."
zone: 10
order: 6
xp: 80
exercises: [tokio-quiz, tokio-fill, tokio-order]
---

Ya sabes cómo funciona un ejecutor por dentro. Ahora toca usar uno de verdad: **tokio**, el ejecutor que usan la mayoría de servidores y herramientas de red escritos en Rust. Trae todo lo que el nuestro no tiene: un pool de threads que se reparten las tareas, temporizadores, red, archivos, canales y mucho más.

## Añadirlo al proyecto

tokio es un crate, así que va en `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

La feature `full` activa todas sus partes. En proyectos grandes se eligen solo las necesarias (`rt-multi-thread`, `macros`, `time`, `net`...), para compilar menos.

## `#[tokio::main]`

Con tokio, `main` puede ser `async`. El atributo `#[tokio::main]` crea el runtime y ejecuta tu `main` dentro, igual que hacía nuestro `block_on`:

```rust
use std::time::Duration;

#[tokio::main]
async fn main() {
    println!("el vigía empieza su guardia");
    tokio::time::sleep(Duration::from_millis(50)).await;
    println!("50 ms después: sin novedad");
}
```

Fíjate en `tokio::time::sleep`: es la versión async de `thread::sleep`. No duerme el thread; crea un future que el runtime despierta a su hora, como el `Timer` que escribiste. Mientras tanto, el thread queda libre para otras tareas.

## `tokio::spawn`: tareas

`tokio::spawn` lanza un future como **tarea** independiente, que el runtime ejecuta por su cuenta. Es el `thread::spawn` del mundo async, pero muchísimo más ligero: lanzar cien mil tareas es normal.

```rust
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let mut handles = Vec::new();

    for tower in 1..=100u64 {
        handles.push(tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(30)).await;
            tower * 2
        }));
    }

    let mut total = 0;
    for handle in handles {
        total += handle.await.unwrap();
    }

    println!("total: {total}"); // 10100
    println!("¿100 esperas de 30 ms? {} ms en total", start.elapsed().as_millis());
}
```

Cien tareas que esperan 30 ms cada una terminan en algo más de 30 ms, no en tres segundos: todas esperan **a la vez**.

`tokio::spawn` devuelve un `JoinHandle`. Al hacer `.await` sobre él, esperas a que la tarea termine y recibes un `Result`: `Ok(valor)`, o `Err` si la tarea hizo panic (igual que `join` en los threads).

## Las tareas viajan entre threads

El runtime normal de tokio tiene **varios threads** (uno por núcleo) y mueve las tareas de uno a otro para aprovecharlos todos. Por eso `tokio::spawn` pide lo mismo que `thread::spawn`:

- `'static`: la tarea no puede tomar prestado nada de quien la lanza. Se usa `async move` y se clonan los datos (o se comparten con `Arc`).
- `Send`: todo lo que la tarea guarda **entre dos `.await`** debe poder cambiar de thread. Un `Rc` o un `RefCell` vivo a través de un `.await` hace que no compile.

```rust
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let treasury = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for village in 1..=10 {
        let treasury = Arc::clone(&treasury);
        handles.push(tokio::spawn(async move {
            *treasury.lock().unwrap() += village;
        }));
    }
    for handle in handles {
        handle.await.unwrap();
    }

    println!("tesoro: {}", treasury.lock().unwrap()); // 55
}
```

Son las mismas herramientas del castillo: `Arc` para compartir, `Mutex` para cambiar por turnos.

## Tests con tokio

Para probar código async, tokio trae `#[tokio::test]`, que hace con cada test lo mismo que `#[tokio::main]` con `main`:

```rust
async fn double(n: u32) -> u32 {
    n * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn doubles() {
        assert_eq!(double(21).await, 42);
    }
}

fn main() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    println!("{}", runtime.block_on(double(21)));
}
```

Ese `main` muestra lo que hay debajo de `#[tokio::main]`: crear un `Runtime` y llamar a su `block_on`.

## Misión

Una pregunta, un programa con tokio que completar y otro que ordenar.
