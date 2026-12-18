---
title: "Varios futures a la vez"
summary: "join para esperar varias cosas juntas y un mini ejecutor que reparte un thread entre muchas tareas."
zone: 10
order: 4
xp: 80
exercises: [join-quiz, join-fill, executor-tasks]
---

Hasta ahora, cada `.await` esperaba a que terminara lo anterior. Pero la gracia de async es **esperar varias cosas a la vez**. En esta lección lo harás de dos formas: combinando futures con `join` y repartiendo un solo thread entre muchas tareas con un mini ejecutor. Sin threads extra.

## Una ayuda: ceder el turno

Para ver el reparto necesitamos tareas que se paren a mitad. `yield_now` (como el de la lección anterior) devuelve `Pending` una vez, despertándose a sí mismo, y a la siguiente da `Ready`: es la forma de decir «sigo luego, que pase otro».

```rust
use std::future::poll_fn;
use std::task::Poll;

fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
}

fn main() {
    let _pause = yield_now();
}
```

## `join`: hacer `poll` a dos futures por turnos

`join` combina dos futures en uno que termina cuando **los dos** han terminado. Su `poll` hace `poll` a cada uno de los que aún no han acabado, y guarda los resultados:

```rust
use std::cell::RefCell;
use std::future::poll_fn;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn join2<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let mut a = pin!(a);
    let mut b = pin!(b);
    let mut ra = None;
    let mut rb = None;
    poll_fn(|cx| {
        if ra.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                ra = Some(v);
            }
        }
        if rb.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                rb = Some(v);
            }
        }
        match (ra.take(), rb.take()) {
            (Some(x), Some(y)) => Poll::Ready((x, y)),
            (x, y) => {
                ra = x;
                rb = y;
                Poll::Pending
            }
        }
    })
    .await
}

async fn patrol(name: &str, log: &RefCell<Vec<String>>) -> usize {
    for round in 1..=2 {
        log.borrow_mut().push(format!("{name}{round}"));
        yield_now().await;
    }
    name.len()
}

fn main() {
    let log = RefCell::new(Vec::new());
    let (a, b) = block_on(join2(patrol("norte", &log), patrol("sur", &log)));
    println!("{:?}", log.borrow()); // ["norte1", "sur1", "norte2", "sur2"]
    println!("{a} {b}"); // 5 3
}

fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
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

Las dos patrullas se **intercalan**: `norte1`, `sur1`, `norte2`, `sur2`. Cada una avanza hasta su `yield_now().await`, cede el turno, y `join2` pasa a la otra. Todo en un solo thread: eso es **concurrencia** sin paralelismo. Si en vez de `yield_now` fueran esperas de red de un segundo cada una, el total sería un segundo y no dos.

Fíjate en que el registro es un `RefCell`, no un `Mutex`: no hay threads, así que no hace falta.

Los ejecutores como tokio traen su `join!` ya hecho, para cualquier número de futures.

## Un mini ejecutor de tareas

`join` sirve cuando sabes de antemano cuántos futures hay. Un **ejecutor de tareas** va más allá: le das tareas cuando quieras (`spawn`) y él las va haciendo avanzar todas. La versión más simple es una cola:

```rust
use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::poll_fn;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

type Task = Pin<Box<dyn Future<Output = ()>>>;

struct Executor {
    queue: VecDeque<Task>,
}

impl Executor {
    fn spawn(&mut self, task: impl Future<Output = ()> + 'static) {
        self.queue.push_back(Box::pin(task));
    }

    fn run(&mut self) {
        let mut cx = Context::from_waker(Waker::noop());
        while let Some(mut task) = self.queue.pop_front() {
            if task.as_mut().poll(&mut cx).is_pending() {
                self.queue.push_back(task); // al final de la cola: le toca a otra
            }
        }
    }
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut executor = Executor { queue: VecDeque::new() };
    for guard in ["Ana", "Leo", "Mía"] {
        let log = Rc::clone(&log);
        executor.spawn(async move {
            log.borrow_mut().push(format!("{guard} entra"));
            yield_now().await;
            log.borrow_mut().push(format!("{guard} sale"));
        });
    }
    executor.run();
    println!("{:?}", log.borrow());
}

fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
}
```

Imprime las tres entradas y luego las tres salidas: cada tarea avanza hasta su pausa y se va al final de la cola. Las tareas se guardan como `Pin<Box<dyn Future<Output = ()>>>` porque cada `async` tiene su propio tipo, y el `'static` del `spawn` asegura que no toman prestado nada que pueda desaparecer mientras esperan en la cola (por eso compartimos el registro con `Rc` y `move`).

Este ejecutor es muy simplificado: vuelve a hacer `poll` a cada tarea pendiente aunque nadie la haya despertado. Uno de verdad solo vuelve a poner en la cola las tareas cuyo waker se ha llamado, y duerme cuando no hay ninguna lista. Pero la idea de fondo es esta: **una cola de tareas y un bucle que les hace `poll`**.

## Misión

Una pregunta, un hueco del ejecutor y tu propio ejecutor de tareas con un `join_all` para esperar una lista entera de futures.
