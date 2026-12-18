---
title: "Arc<T> y Arc<Mutex<T>>"
summary: "Varios dueños entre threads con Arc, y el patrón clásico Arc<Mutex<T>>."
zone: 9
order: 5
xp: 70
exercises: [arc-quiz, arc-fill, arc-bank]
---

Con `thread::scope` los threads pueden tomar prestado un `Mutex`. Pero los threads de `thread::spawn` no toman prestado nada: necesitan ser **dueños** de lo que usan. ¿Cómo pueden ser dueños varios threads del mismo mutex? En el Río Funcional viste la respuesta para un solo thread: `Rc`. Para varios threads, su hermano mayor: **`Arc`**.

## `Rc` no sirve entre threads

```rust compile_fail=E0277
use std::rc::Rc;
use std::thread;

fn main() {
    let banner = Rc::new(String::from("león dorado"));
    let copy = Rc::clone(&banner);
    let handle = thread::spawn(move || {
        println!("el estandarte: {copy}");
    });
    handle.join().unwrap();
}
```

El error dice que `Rc<String>` `cannot be sent between threads safely`. El motivo: `Rc` lleva la cuenta de dueños con un número normal. Si dos threads clonaran o soltaran su `Rc` a la vez, los dos podrían leer la cuenta, cambiarla y escribirla pisándose, y la cuenta quedaría mal: la memoria se liberaría antes de tiempo o nunca. El compilador lo impide.

## `Arc`: el `Rc` atómico

`Arc<T>` (*atomically reference counted*) es igual que `Rc<T>`, pero su cuenta usa operaciones **atómicas**, que el procesador garantiza aunque varios threads las hagan a la vez. Cuesta un poco más, por eso existen los dos: `Rc` para un thread, `Arc` para varios.

```rust
use std::sync::Arc;
use std::thread;

fn main() {
    let banner = Arc::new(String::from("león dorado"));
    let mut handles = Vec::new();

    for tower in 1..=3 {
        let banner = Arc::clone(&banner);
        handles.push(thread::spawn(move || {
            format!("la torre {tower} iza el {banner}")
        }));
    }

    for handle in handles {
        println!("{}", handle.join().unwrap());
    }
    println!("dueños al final: {}", Arc::strong_count(&banner)); // 1
}
```

El patrón es siempre el mismo: **antes** de cada `spawn`, un `Arc::clone` (que solo copia el puntero y suma 1 a la cuenta), y ese clon se mueve dentro del thread. Cuando el thread termina, su clon se suelta y la cuenta baja.

## `Arc<Mutex<T>>`: compartido y modificable

`Arc` solo da acceso de **lectura**, como `Rc`. Para cambiar el dato compartido hace falta algo dentro que ponga orden: un `Mutex`. Juntos forman el patrón más famoso de la concurrencia en Rust, primo de `Rc<RefCell<T>>`:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let treasury = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();

    for village in ["Robledo", "Pinar", "Vado"] {
        let treasury = Arc::clone(&treasury);
        handles.push(thread::spawn(move || {
            treasury.lock().unwrap().push(format!("tributo de {village}"));
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let mut tributes = treasury.lock().unwrap().clone();
    tributes.sort();
    println!("{tributes:?}");
}
```

Cada pieza tiene su papel:

| Pieza | Para qué |
| --- | --- |
| `Arc` | Varios threads son dueños del mismo dato. |
| `Mutex` | Solo uno a la vez lo cambia. |
| `Arc::clone` | Un dueño más, antes de cada `spawn`. |
| `lock()` | Pedir el turno para usarlo. |

## Un struct que se comparte solo

Es muy cómodo esconder el `Arc<Mutex<...>>` dentro de un struct que derive `Clone`. Clonar el struct clona el `Arc`, así que todos los clones ven **los mismos** datos:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
struct Scoreboard {
    points: Arc<Mutex<u32>>,
}

impl Scoreboard {
    fn add(&self, n: u32) {
        *self.points.lock().unwrap() += n;
    }

    fn total(&self) -> u32 {
        *self.points.lock().unwrap()
    }
}

fn main() {
    let board = Scoreboard { points: Arc::new(Mutex::new(0)) };
    let handles: Vec<_> = (1..=4)
        .map(|knight| {
            let board = board.clone();
            thread::spawn(move || board.add(knight * 10))
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    println!("puntos: {}", board.total()); // 100
}
```

Quien usa `Scoreboard` no ve ni el `Arc` ni el `Mutex`: clona el marcador y llama a sus métodos desde cualquier thread.

## Misión

Una pregunta, un hueco con `Arc` y el banco del castillo pagando a sus guardias desde varios threads.
