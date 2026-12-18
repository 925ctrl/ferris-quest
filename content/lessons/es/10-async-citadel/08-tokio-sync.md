---
title: "Canales y cerrojos async"
summary: "tokio::sync: canales mpsc y oneshot, un Mutex que se puede esperar y spawn_blocking para el trabajo pesado."
zone: 10
order: 8
xp: 80
exercises: [tchan-quiz, tchan-fill, tchan-order]
---

En el castillo usaste canales y `Mutex` de la biblioteca estándar para coordinar threads. Las tareas de tokio necesitan versiones que **esperan con `.await`** en lugar de bloquear el thread. Las encontrarás en `tokio::sync`.

## `mpsc`: el canal async

`tokio::sync::mpsc::channel(n)` crea un canal como el de `std`, pero con una **capacidad** `n`: si el buffer está lleno, `send` espera (con `.await`) a que haya hueco. Eso frena a un emisor demasiado rápido, algo que se llama *backpressure*.

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(8);

    for tower in 1..=3 {
        let tx = tx.clone();
        tokio::spawn(async move {
            for signal in 1..=2 {
                tx.send(format!("torre {tower}, señal {signal}")).await.unwrap();
            }
        });
    }
    drop(tx); // si no, el receptor esperaría para siempre

    let mut count = 0;
    while let Some(message) = rx.recv().await {
        println!("{message}");
        count += 1;
    }
    println!("{count} señales recibidas"); // 6
}
```

Es igual que con los threads: se clona el emisor para cada tarea, `recv().await` da `None` cuando ya no queda ningún emisor, y por eso soltamos el original con `drop(tx)`. El orden de las señales entre torres puede cambiar en cada ejecución.

## `oneshot`: una sola respuesta

`oneshot::channel()` es un canal para **un único valor**. Sirve para pedirle algo a otra tarea y esperar su respuesta. Su emisor no se clona, y `send` no necesita `.await`:

```rust
use tokio::sync::{mpsc, oneshot};

// Una petición lleva dentro el canal por el que hay que responder.
struct Question {
    word: String,
    reply: oneshot::Sender<usize>,
}

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<Question>(4);

    // El sabio de la torre responde preguntas mientras le lleguen.
    tokio::spawn(async move {
        while let Some(question) = rx.recv().await {
            let _ = question.reply.send(question.word.chars().count());
        }
    });

    for word in ["dragón", "ciudadela"] {
        let (reply, answer) = oneshot::channel();
        tx.send(Question { word: word.to_string(), reply }).await.unwrap();
        println!("{word}: {} letras", answer.await.unwrap());
    }
}
```

Este patrón (una tarea dueña de unos datos, que atiende peticiones por un canal y contesta por `oneshot`) es muy común: evita compartir datos con `Mutex`, porque solo una tarea los toca.

## El `Mutex` de tokio

¿Se puede usar `std::sync::Mutex` dentro de una tarea? Sí, **siempre que no mantengas el guard a través de un `.await`**. Si necesitas tener el cerrojo cogido mientras esperas algo, usa `tokio::sync::Mutex`: su `lock()` es un future, y mientras espera el turno no bloquea el thread.

```rust
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

#[tokio::main]
async fn main() {
    let ledger = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();

    for scribe in ["Ana", "Leo"] {
        let ledger = Arc::clone(&ledger);
        handles.push(tokio::spawn(async move {
            let mut pages = ledger.lock().await; // espera su turno sin bloquear
            pages.push(format!("{scribe} empieza"));
            tokio::time::sleep(Duration::from_millis(10)).await; // con el cerrojo cogido
            pages.push(format!("{scribe} termina"));
        }));
    }
    for handle in handles {
        handle.await.unwrap();
    }

    println!("{:?}", ledger.lock().await);
}
```

Cada escriba escribe sus dos líneas seguidas: nadie se cuela entre medias, aunque haya un `sleep` en el centro. La regla práctica: usa el `Mutex` de `std` para secciones cortas sin `.await` (es más rápido), y el de tokio cuando el cerrojo tenga que cruzar un `.await`.

## `spawn_blocking`: el trabajo pesado, aparte

Las tareas async deben llegar pronto a su siguiente `.await`. Un cálculo largo o una función que bloquea (leer un archivo grande con `std::fs`, comprimir datos...) acapara el thread y frena a todas las demás. Para eso está `tokio::task::spawn_blocking`: ejecuta una closure normal en un **pool de threads aparte**, pensado para bloquear, y te da un `JoinHandle` que puedes esperar:

```rust
fn count_primes(limit: u64) -> usize {
    (2..limit).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).count()
}

#[tokio::main]
async fn main() {
    let heavy = tokio::task::spawn_blocking(|| count_primes(50_000));
    // mientras tanto, las tareas async siguen a su ritmo
    let primes = heavy.await.unwrap();
    println!("primos por debajo de 50 000: {primes}"); // 5133
}
```

## Misión

Una pregunta, un canal que completar y un pedido con respuesta `oneshot` que ordenar.
