---
title: "El trait Future"
summary: "Qué hay debajo de async: poll, Poll::Ready, Poll::Pending y escribir un future a mano."
zone: 10
order: 2
xp: 80
exercises: [future-quiz, future-fill, future-tolls]
---

`async` y `.await` son cómodos, pero esconden lo que pasa de verdad. En esta lección levantamos la tapa: verás el trait `Future`, escribirás un future a mano y entenderás qué significa exactamente «esperar» en Rust.

## El trait

Todo future implementa este trait de la biblioteca estándar (simplificado):

```text
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

- `Output` es el tipo del resultado final.
- `poll` es la única función. El ejecutor la llama para **hacer avanzar** el future, y la respuesta es un `Poll`:

```text
pub enum Poll<T> {
    Ready(T),   // terminé: aquí tienes el resultado
    Pending,    // aún no: vuelve a preguntarme más tarde
}
```

Ejecutar un future es llamar a `poll` hasta que da `Ready`. Eso es todo lo que hace el `block_on` de la lección anterior.

No te preocupes todavía por `Pin<&mut Self>`: para casi todos los structs funciona como un `&mut self` normal. La próxima lección explica por qué existe.

## Un future hecho a mano

Este future necesita que lo pregunten varias veces antes de terminar, como una cuenta atrás:

```rust
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Countdown {
    remaining: u32,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.remaining == 0 {
            return Poll::Ready("¡las puertas se abren!");
        }
        println!("faltan {}...", self.remaining);
        self.remaining -= 1;
        cx.waker().wake_by_ref(); // «pregúntame otra vez»
        Poll::Pending
    }
}

fn main() {
    println!("{}", block_on(Countdown { remaining: 3 }));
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

Imprime `faltan 3...`, `faltan 2...`, `faltan 1...` y, en la cuarta llamada a `poll`, el mensaje final.

## El `Context` y el waker

¿Qué es eso de `cx.waker().wake_by_ref()`? Un ejecutor de verdad **no** pregunta sin parar (eso gastaría el procesador entero en nada). Cuando un future da `Pending`, el ejecutor lo aparta y no lo vuelve a mirar hasta que alguien lo **despierte**.

El `Context` lleva dentro un **waker**: un objeto que, al llamar a `wake()`, le dice al ejecutor «este future ya puede avanzar, vuelve a hacerle `poll`». De ahí sale la regla más importante del trait:

> Si `poll` devuelve `Pending`, el future debe asegurarse de que alguien llame al waker cuando pueda avanzar. Si nadie lo llama, el future se queda dormido para siempre.

En `Countdown`, el future se despierta a sí mismo al momento porque en la siguiente vuelta ya puede avanzar. Un future que espera un mensaje de red guardaría una copia del waker (`cx.waker().clone()`) y la llamaría cuando llegue el mensaje. Nuestro `block_on` usa `Waker::noop()`, un waker que no hace nada, porque pregunta sin parar de todos modos. En la próxima lección harás uno que de verdad duerma.

## Lo que hace `async` por ti

Cuando escribes un `async fn`, el compilador lo convierte en un struct que implementa `Future`: una **máquina de estados** con un estado por cada `.await`. Cada vez que se llama a su `poll`, avanza hasta el siguiente `.await`; si el future al que espera da `Pending`, él también devuelve `Pending`, y la próxima vez sigue desde ese mismo punto.

Por eso las variables locales de un `async fn` sobreviven entre esperas: viven dentro de ese struct, no en la pila.

## Futures de la biblioteca estándar

`std::future` trae algunos futures listos para usar:

```rust
use std::future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn treasure() -> u32 {
    let gold = future::ready(40).await;
    let mut checks = 0;
    let silver = future::poll_fn(|cx| {
        checks += 1;
        if checks < 3 {
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(2)
        }
    })
    .await;
    gold + silver
}

fn main() {
    println!("tesoro: {}", block_on(treasure())); // 42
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

- `future::ready(v)` está listo a la primera, con el valor `v`.
- `future::poll_fn(closure)` crea un future cuyo `poll` es la closure: muy útil para escribir un future pequeño sin declarar un struct.
- `future::pending()` nunca termina.

## Misión

Una pregunta, un `poll` por completar y los peajes del camino a la ciudadela.
