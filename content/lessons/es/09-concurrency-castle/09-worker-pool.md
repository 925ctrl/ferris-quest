---
title: "Un pool de workers"
summary: "Unos pocos threads que se reparten muchas tareas: canales, Arc<Mutex<Receiver>> y un cierre ordenado."
zone: 9
order: 9
xp: 80
exercises: [pool-quiz, pool-fill, pool-build]
---

Lanzar un thread por cada tarea funciona con diez tareas, pero no con diez mil: cada thread cuesta memoria y tiempo de arranque, y tener miles a la vez satura el procesador. La solución habitual es un **pool de workers**: unos pocos threads (los *workers*) que viven todo el rato y se van repartiendo las tareas de una cola. Montar uno junta casi todo lo que has visto en el castillo.

## La pieza clave: compartir el receptor

Las tareas viajan por un canal. El problema es que un canal tiene un solo receptor, y queremos que lo usen **varios** workers. Ya sabes cómo se comparte algo entre threads y se usa por turnos: `Arc<Mutex<Receiver>>`. Cada worker, cuando está libre, toma el candado, saca **una** tarea, suelta el candado y la ejecuta.

¿Y qué es una tarea? Cualquier closure que se ejecute una vez y se pueda enviar a otro thread: `Box<dyn FnOnce() + Send + 'static>`. Va en una `Box` porque cada closure tiene su propio tipo, como viste en el Río Funcional.

## Un pool completo

```rust
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
}

impl ThreadPool {
    fn new(size: usize) -> Self {
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size).map(|_| spawn_worker(Arc::clone(&receiver))).collect();
        ThreadPool { workers, sender: Some(sender) }
    }

    fn execute(&self, job: impl FnOnce() + Send + 'static) {
        if let Some(sender) = &self.sender {
            sender.send(Box::new(job)).unwrap();
        }
    }
}

fn spawn_worker(receiver: Arc<Mutex<Receiver<Job>>>) -> JoinHandle<()> {
    thread::spawn(move || loop {
        // El candado se suelta al final de esta línea, antes de ejecutar la tarea.
        let message = receiver.lock().unwrap().recv();
        match message {
            Ok(job) => job(),
            Err(_) => break, // el canal se cerró: no habrá más tareas
        }
    })
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take()); // cerrar el canal
        for worker in self.workers.drain(..) {
            worker.join().unwrap(); // esperar a que cada worker acabe
        }
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    {
        let pool = ThreadPool::new(3);
        for order in 1..=6 {
            let tx = tx.clone();
            pool.execute(move || tx.send(order * order).unwrap());
        }
    } // aquí se ejecuta el Drop del pool: termina todas las tareas y cierra
    drop(tx);

    let mut results: Vec<u32> = rx.iter().collect();
    results.sort();
    println!("{results:?}"); // [1, 4, 9, 16, 25, 36]
}
```

Vamos por partes.

### Los workers

Cada worker es un `loop` que pide tareas. La línea `let message = receiver.lock().unwrap().recv();` es delicada: el guard del candado se suelta **al acabar la sentencia**, así que el worker ya no tiene el candado cuando ejecuta `job()`. Si ejecutara la tarea con el candado cogido, los demás workers no podrían sacar tareas y el pool trabajaría de uno en uno.

### `execute`

Mete la closure en una `Box` y la envía. El límite `FnOnce() + Send + 'static` es justo lo que pide `thread::spawn`, y por el mismo motivo: la tarea viaja a otro thread y puede ejecutarse en cualquier momento.

### Un cierre ordenado con `Drop`

Cuando el pool se suelta, hay que terminar bien: dejar que se acaben las tareas pendientes y esperar a los workers. El truco está en el `sender`, guardado en un `Option`:

1. `self.sender.take()` lo saca del `Option` y `drop` lo suelta. Ya no queda ningún emisor, así que el canal se cierra.
2. Cada worker termina las tareas que quedaban en la cola; cuando la cola está vacía, `recv()` devuelve `Err` y el worker sale del `loop`.
3. `join` espera a cada worker. `drain(..)` saca los handles del `Vec`, porque `join` necesita ser dueño de cada uno.

El `Option` hace falta porque en `drop` solo tenemos `&mut self`, y no se puede mover un campo fuera de una referencia; `take()` lo cambia por `None` y nos da el valor.

## ¿Cuántos workers?

Para tareas que hacen cálculos, lo normal es uno por núcleo. La biblioteca estándar te dice cuántos hay:

```rust
use std::thread;

fn main() {
    let cores = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("este ordenador puede ejecutar {cores} threads a la vez");
}
```

En proyectos reales se suele usar un crate ya hecho, como `rayon` (que reparte iteradores entre threads con solo cambiar `iter()` por `par_iter()`) o `crossbeam`. Pero ahora sabes qué hay por dentro.

## Misión

Una pregunta, un hueco del worker y tu propio pool, con una función que reparte cálculos entre sus workers.
