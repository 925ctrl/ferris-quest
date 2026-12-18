---
title: "Bloques, closures y traits async"
summary: "async más allá de las funciones: bloques async move, closures async, impl Future y async fn en traits."
zone: 10
order: 5
xp: 80
exercises: [asyncb-quiz, asyncb-fill, async-gates]
---

`async fn` es la forma más común de crear futures, pero no la única. En esta lección verás el resto de herramientas del lenguaje: bloques, closures y traits async. Todas siguen la misma idea: producen un future que no hace nada hasta que alguien lo ejecuta.

Todos los ejemplos usan el mismo `block_on` de siempre, al final de cada bloque.

## Bloques `async`

Un bloque `async { ... }` es una expresión que crea un future en el sitio, sin declarar una función. Con `move`, el bloque se queda con la propiedad de lo que usa, igual que una closure:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn count_arrows(quiver: &[u32]) -> u32 {
    quiver.iter().sum()
}

fn main() {
    let quiver = vec![3, 5, 2];
    let archer = String::from("Ana");

    let report = async move {
        let arrows = count_arrows(&quiver).await;
        format!("{archer} tiene {arrows} flechas")
    };

    println!("{}", block_on(report));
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

Un detalle: dentro de un bloque `async` se puede usar `?`, pero el compilador no sabe de qué tipo es el error del bloque. Se le dice en el último valor: `Ok::<u32, String>(total)`.

## Devolver `impl Future`

`async fn f() -> T` es casi lo mismo que `fn f() -> impl Future<Output = T>`. La segunda forma sirve cuando quieres hacer algo **ya**, antes de crear el future:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn fetch_scroll(id: u32) -> impl Future<Output = String> {
    println!("pedido el pergamino {id}"); // esto pasa al llamar, no al esperar
    async move { format!("pergamino nº {id}") }
}

fn main() {
    let scroll = fetch_scroll(7);
    println!("{}", block_on(scroll));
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

## Closures `async`

Una closure también puede ser async: `async |x| ...`. Al llamarla, devuelve un future. Para recibirlas como parámetro se usan los traits **`AsyncFn`**, **`AsyncFnMut`** y **`AsyncFnOnce`**, que son los primos async de `Fn`, `FnMut` y `FnOnce`:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn for_each_gate(gates: &[&str], check: impl AsyncFn(&str) -> bool) -> usize {
    let mut open = 0;
    for gate in gates {
        if check(gate).await {
            open += 1;
        }
    }
    open
}

fn main() {
    let password = String::from("dragón");
    let open = block_on(for_each_gate(&["norte", "sur", "este"], async |gate| {
        gate.len() <= 4 && !password.is_empty()
    }));
    println!("puertas abiertas: {open}"); // 2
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

La closure toma prestado `password` como cualquier closure, y dentro de ella se puede usar `.await`.

## `async fn` en traits

Un trait puede tener métodos `async`, y cada tipo los implementa a su manera:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

trait Sentinel {
    async fn allows(&self, visitor: &str) -> bool;
}

struct Password(String);
struct GuestList(Vec<String>);

impl Sentinel for Password {
    async fn allows(&self, visitor: &str) -> bool {
        visitor == self.0
    }
}

impl Sentinel for GuestList {
    async fn allows(&self, visitor: &str) -> bool {
        self.0.iter().any(|name| name == visitor)
    }
}

async fn both_allow(a: &impl Sentinel, b: &impl Sentinel, visitor: &str) -> bool {
    a.allows(visitor).await && b.allows(visitor).await
}

fn main() {
    let gate = Password(String::from("Leo"));
    let list = GuestList(vec![String::from("Ana"), String::from("Leo")]);
    println!("{}", block_on(both_allow(&gate, &list, "Leo"))); // true
    println!("{}", block_on(both_allow(&gate, &list, "Ana"))); // false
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

Dos limitaciones que conviene conocer:

- Un trait con `async fn` **no se puede usar como `dyn Trait`**: cada implementación devuelve un future de un tipo distinto. Se usa con genéricos (`impl Sentinel`), como aquí.
- Si el trait es `pub`, el compilador avisa con el lint `async_fn_in_trait`: quien lo use no puede exigir que los futures sean `Send` (algo que pide tokio al repartir tareas entre threads). En tu propio código puedes desactivarlo con `#[allow(async_fn_in_trait)]`; las bibliotecas suelen escribir la versión larga, `fn allows(&self, ...) -> impl Future<Output = bool> + Send`.

## Misión

Una pregunta, un bloque `async move` por completar y las puertas de la ciudadela, con sus guardianes async y un reintento con closure async.
