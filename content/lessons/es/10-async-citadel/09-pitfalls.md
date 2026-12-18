---
title: "Trampas de async"
summary: "Los errores más comunes: olvidar .await, bloquear el ejecutor y mantener cerrojos o Rc a través de un .await."
zone: 10
order: 9
xp: 80
exercises: [pitfall-quiz, pitfall-send-quiz, yield-chunks]
---

Async tiene unas pocas trampas en las que cae casi todo el mundo al empezar. Ya conoces las piezas que las explican (futures perezosos, `poll` por turnos, tareas que viajan entre threads), así que ahora es fácil entenderlas.

## Trampa 1: olvidar el `.await`

Un future no hace nada hasta que se espera. Si olvidas el `.await`, no tienes el resultado, sino el future sin ejecutar:

```rust compile_fail=E0308
async fn count_guards() -> u32 {
    12
}

async fn report() {
    let guards: u32 = count_guards(); // falta .await
    println!("{guards} guardias");
}

fn main() {
    let _ = report();
}
```

Aquí el compilador te salva porque esperabas un `u32` y recibe un future (error `E0308`, tipos distintos). Pero si no usas el resultado, por ejemplo `save_report();` a secas, solo te avisa con un *warning*: «futures do nothing unless you `.await` or poll them». **Nunca ignores ese aviso**: significa que ese código no se está ejecutando.

## Trampa 2: bloquear el ejecutor

Un ejecutor solo puede cambiar de tarea cuando la actual devuelve `Pending`, es decir, en un `.await` que tenga que esperar. Una tarea que hace un cálculo largo sin ningún `.await` (o que llama a `thread::sleep`, o lee un archivo con `std::fs`) **no suelta el thread**, y las demás tareas de ese thread se quedan paradas. Míralo con el mini ejecutor de la lección 4:

```rust
use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::poll_fn;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut queue: VecDeque<Pin<Box<dyn Future<Output = ()>>>> = VecDeque::new();

    let greedy_log = Rc::clone(&log);
    queue.push_back(Box::pin(async move {
        for step in 1..=3 {
            greedy_log.borrow_mut().push(format!("acaparador {step}")); // sin .await
        }
    }));
    let polite_log = Rc::clone(&log);
    queue.push_back(Box::pin(async move {
        for step in 1..=3 {
            polite_log.borrow_mut().push(format!("educado {step}"));
            yield_now().await;
        }
    }));
    let watch_log = Rc::clone(&log);
    queue.push_back(Box::pin(async move {
        watch_log.borrow_mut().push(String::from("vigía: ¡por fin me toca!"));
    }));

    let mut cx = Context::from_waker(Waker::noop());
    while let Some(mut task) = queue.pop_front() {
        if task.as_mut().poll(&mut cx).is_pending() {
            queue.push_back(task);
        }
    }
    for line in log.borrow().iter() {
        println!("{line}");
    }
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

El acaparador hace sus tres pasos de golpe y el vigía espera; el educado cede el turno en cada paso y deja pasar al vigía enseguida. Con tres pasos no se nota, pero con un bucle de diez segundos, **todo** lo demás de ese thread se congela diez segundos: peticiones sin responder, temporizadores que no suenan...

Las soluciones:

- Para esperar, `tokio::time::sleep(...).await`, nunca `thread::sleep`.
- Para trabajo pesado o funciones que bloquean, `tokio::task::spawn_blocking`.
- Para bucles largos que tienen que seguir siendo async, ceder el turno de vez en cuando con `tokio::task::yield_now().await`.

## Trampa 3: un guard de `std::sync::Mutex` a través de un `.await`

Esto no compila:

```text
let mut guard = shared.lock().unwrap();             // std::sync::Mutex
tokio::time::sleep(Duration::from_millis(10)).await; // el guard sigue vivo aquí
*guard += 1;

error: future cannot be sent between threads safely
```

¿Por qué? Todo lo que sigue vivo a través de un `.await` se guarda dentro del future, y la tarea de `tokio::spawn` puede cambiar de thread en cada `.await`. Un `MutexGuard` de `std` no es `Send`: tiene que soltarse en el mismo thread que lo cogió. Además, aunque compilara, tener un cerrojo cogido mientras esperas bloquearía a las demás tareas que lo quieren.

La solución habitual es **soltar el guard antes del `.await`**, encerrándolo en un bloque:

```rust
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let counter = Arc::new(Mutex::new(0));
    let shared = Arc::clone(&counter);
    let task = tokio::spawn(async move {
        {
            let mut guard = shared.lock().unwrap();
            *guard += 1;
        } // el guard se suelta aquí, antes de esperar
        tokio::time::sleep(Duration::from_millis(10)).await;
        *shared.lock().unwrap() += 1;
    });
    task.await.unwrap();
    println!("contador: {}", counter.lock().unwrap()); // 2
}
```

Si de verdad necesitas el cerrojo durante la espera, usa `tokio::sync::Mutex`, como viste en la lección anterior.

## Trampa 4: `Rc` y `RefCell` a través de un `.await`

Es el mismo error por la misma razón: un `Rc` no es `Send`, así que no puede vivir a través de un `.await` dentro de una tarea de `tokio::spawn`.

```text
let banner = Rc::new(String::from("hola"));
tokio::task::yield_now().await; // banner sigue vivo aquí
println!("{banner}");

error: future cannot be sent between threads safely
```

Soluciones: usar `Arc` en lugar de `Rc` (y `Mutex` en lugar de `RefCell`), o hacer que el `Rc` termine antes del `.await`. Solo importa lo que **cruza** un `.await`: un `Rc` que se crea y se suelta entre dos `.await` no molesta.

```rust
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let task = tokio::spawn(async {
        let banner = Arc::new(String::from("hola"));
        tokio::task::yield_now().await;
        banner.len()
    });
    println!("{}", task.await.unwrap()); // 4
}
```

## Misión

Dos preguntas sobre trampas y una tarea larga que aprende a ceder el turno.
