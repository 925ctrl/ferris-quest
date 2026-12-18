---
title: "Pin y un ejecutor de verdad"
summary: "Por qué los futures se fijan con Pin, y un block_on que duerme hasta que lo despiertan."
zone: 10
order: 3
xp: 80
exercises: [waker-quiz, pin-fill, executor-park]
---

Nuestro `block_on` tiene dos misterios: ese `pin!` del principio y un `Waker::noop()` que no hace nada mientras el bucle pregunta sin descanso, gastando el procesador entero. En esta lección resolvemos los dos y construimos un ejecutor que **duerme** mientras espera.

## ¿Por qué `Pin`?

Recuerda que un `async fn` se convierte en un struct con sus variables locales dentro. Mira esto:

```rust
async fn read_banner() -> usize {
    let banner = String::from("la ciudadela nunca duerme");
    let first_word = banner.split(' ').next().unwrap_or("");
    std::future::ready(()).await;
    first_word.len()
}

fn main() {
    let _future = read_banner();
}
```

`first_word` es una referencia que apunta **dentro de** `banner`, y las dos viven en el mismo struct del future, porque sobreviven al `.await`. Es un struct que se apunta a sí mismo. Si alguien **moviera** ese future a otra posición de memoria después de empezar a ejecutarlo, `banner` cambiaría de sitio pero `first_word` seguiría apuntando al sitio viejo. Memoria rota.

`Pin<P>` es la solución: envuelve un puntero (`Pin<&mut T>`, `Pin<Box<T>>`) y **promete que el valor ya no se moverá** mientras exista. Por eso `poll` recibe `self: Pin<&mut Self>`: solo se puede hacer `poll` a un future fijado, y una vez fijado se queda quieto.

## Fijar un future

Hay dos formas habituales:

- `pin!(future)` lo fija **en la pila** de la función actual. Es lo que usa `block_on`.
- `Box::pin(future)` lo fija **en el montón** y te da un `Pin<Box<...>>`, que se puede guardar y mover (se mueve la caja, no el future de dentro).

`Box::pin` sirve, por ejemplo, para guardar futures de tipos distintos en un mismo `Vec`, como hacías con `Box<dyn Fn>`:

```rust
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

async fn north() -> u32 {
    3
}

async fn south() -> u32 {
    4
}

fn main() {
    let towers: Vec<Pin<Box<dyn Future<Output = u32>>>> = vec![Box::pin(north()), Box::pin(south())];
    let mut total = 0;
    for tower in towers {
        total += block_on(tower);
    }
    println!("vigías: {total}"); // 7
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

## `Unpin`: casi todo se puede mover

La mayoría de los tipos (números, `String`, `Vec`, tus structs normales) no se apuntan a sí mismos, así que moverlos nunca es peligroso. Esos tipos implementan el trait automático **`Unpin`**, y para ellos `Pin` es transparente: un `Pin<&mut T>` funciona como un `&mut T`. Por eso en la lección anterior podías escribir `self.remaining -= 1` sin problemas.

Los futures que genera `async` normalmente **no** son `Unpin`, y por eso hay que fijarlos antes de hacerles `poll`. En el día a día, `.await` y los ejecutores lo hacen por ti; solo te encontrarás con `Pin` cuando escribas futures a mano o los guardes en estructuras.

## Despertar de verdad: el trait `Wake`

Ahora, el waker. Para crear uno propio, la biblioteca estándar ofrece el trait `std::task::Wake`: implementas `wake` para tu tipo, lo metes en un `Arc` y lo conviertes en `Waker` con `Waker::from`.

¿Qué hace nuestro waker? Usaremos dos funciones de los threads:

- `thread::park()` duerme el thread actual hasta que alguien lo despierte.
- `handle.unpark()` despierta a ese thread. Si llega **antes** del `park`, se guarda, y el siguiente `park` vuelve enseguida: el aviso no se pierde.

## Un `block_on` que duerme

```rust
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

/// Despertar = desaparcar el thread que ejecuta el future.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(), // a dormir hasta que nos despierten
        }
    }
}

/// Un future que termina tras `ms` milisegundos, sin bloquear a nadie mientras espera.
struct Timer {
    ms: u64,
    state: Option<Arc<Mutex<(bool, Waker)>>>,
}

impl Future for Timer {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if let Some(state) = &self.state {
            let mut state = state.lock().unwrap();
            if state.0 {
                return Poll::Ready(());
            }
            state.1 = cx.waker().clone(); // por si nos han movido de ejecutor
            return Poll::Pending;
        }
        // Primer poll: un ayudante duerme por nosotros y nos despierta al acabar.
        let state = Arc::new(Mutex::new((false, cx.waker().clone())));
        let helper = Arc::clone(&state);
        let ms = self.ms;
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(ms));
            let mut state = helper.lock().unwrap();
            state.0 = true;
            state.1.wake_by_ref();
        });
        self.state = Some(state);
        Poll::Pending
    }
}

fn main() {
    let message = block_on(async {
        Timer { ms: 20, state: None }.await;
        "el vigía ha esperado 20 ms durmiendo"
    });
    println!("{message}");
}
```

Sigue el recorrido:

1. `block_on` hace `poll` al future, que hace `poll` al `Timer`. Es la primera vez: el `Timer` lanza un thread ayudante, guarda el waker y devuelve `Pending`.
2. `block_on` recibe `Pending` y hace `park()`: el thread se duerme. Cero gasto de procesador.
3. A los 20 ms, el ayudante marca el temporizador como terminado y llama a `wake`, que hace `unpark`.
4. `block_on` se despierta, vuelve a hacer `poll` y esta vez todo da `Ready`.

Así funcionan los ejecutores de verdad, aunque con más piezas: tokio no lanza un thread por temporizador, sino que tiene un solo «reloj» que despierta a todos los futures dormidos a su hora, y lo mismo con la red.

## Misión

Una pregunta, un future que fijar y tu propio `block_on` que duerme en vez de preguntar sin parar.
