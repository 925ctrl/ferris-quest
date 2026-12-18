---
title: "La Guardiana de la Ciudadela"
summary: "Jefe final: un ejecutor con reloj virtual y un buzón async que despierta a quien espera."
zone: 10
order: 10
xp: 200
boss: true
exercises: [boss-clock, boss-mailbox]
---

En lo alto de la Ciudadela Async, la Guardiana atiende mil asuntos a la vez sin moverse de su sitio y sin perder el hilo de ninguno. Para entregarte la insignia, te pide que construyas con tus propias manos las dos piezas que hacen posible su magia: un reloj que decide cuándo despierta cada tarea y un buzón que avisa a quien espera carta.

Las dos pruebas usan solo la biblioteca estándar: es lo que hay por dentro de tokio, en pequeño.

## Prueba 1: el reloj de la ciudadela

En la Ciudadela el tiempo no lo marca el sol, sino la Guardiana. Su reloj es **virtual**: solo avanza cuando el ejecutor lo dice, así que los programas que lo usan son rápidos y siempre dan el mismo resultado. Los propios tests de tokio usan un truco parecido para no esperar de verdad.

- `Clock` es un reloj compartido que empieza en 0. Por dentro tiene un `Rc<Cell<u64>>`, así que clonarlo es barato y todos los clones ven la misma hora.
- `clock.sleep(ticks)` crea un future `Sleep` con un plazo: la hora actual más `ticks`. Su `poll` da `Ready` cuando el reloj llega al plazo; si no, `Pending`.
- `run(clock, tasks)` es el ejecutor. Trabaja por rondas: en cada ronda hace `poll` **una vez** a cada tarea pendiente, en el orden de la lista, y quita las que terminan. Si después de la ronda quedan tareas, el reloj avanza un tic. Devuelve la hora a la que terminó la última tarea.
- `timeout(clock, ticks, future)` es el `timeout` de tokio, con el reloj de la Guardiana: en cada `poll` prueba primero el future y después un `sleep(ticks)`. Da `Some(valor)` si el future termina a tiempo (también si termina justo en el tic del plazo) y `None` si gana el plazo. Recuerda lo que significa: el future que pierde se cancela, y su código posterior nunca se ejecuta.

El consejo de la Guardiana: `Vec::retain_mut` recorre la lista y quita los elementos para los que la closure da `false`, conservando el orden. Es justo lo que necesita una ronda.

## Prueba 2: el buzón de la torre

Los mensajeros dejan cartas en el buzón de la torre, y la Guardiana las recoge sin quedarse mirando el buzón: duerme hasta que llega algo. Construye ese buzón, un `mpsc` de tokio en pequeño para un solo thread.

- Emisores y receptor comparten un `Rc<RefCell<Inner<T>>>` con tres cosas: la cola de cartas, cuántos emisores quedan y el `Waker` del receptor, si está esperando. `mailbox()` crea el buzón con un emisor.
- `send(valor)` deja la carta al final de la cola y, si hay un waker guardado, **lo saca** (`take`) y lo despierta. No hace falta `.await`: el buzón no tiene límite.
- Clonar un `Sender` suma un emisor. Soltarlo resta uno con un `impl Drop`, y si era el último, despierta al receptor: tiene que enterarse de que ya no llegarán más cartas.
- `recv().await` tiene tres casos, en este orden: si hay cartas, da `Some(la más antigua)`; si no, y no queda ningún emisor, da `None`; si no, guarda el waker del contexto y da `Pending`.
- `pending()` dice cuántas cartas esperan en la cola.

Cuidado con el orden de `recv`: aunque ya no queden emisores, las cartas que hay en la cola se entregan antes de dar `None`. Y fíjate en que nadie llama a `wake` sin motivo: el receptor solo se despierta cuando hay algo nuevo que mirar.

Supera las dos pruebas para ganar la insignia de la ciudadela.
