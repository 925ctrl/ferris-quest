---
title: "RwLock y atómicos"
summary: "Muchos lectores y un escritor con RwLock, y contadores sin candado con los tipos atómicos."
zone: 9
order: 7
xp: 80
exercises: [atomic-quiz, atomic-fill, rwlock-config]
---

`Mutex` es la herramienta para todo, pero no siempre la más fina. Si casi todos los threads solo **leen**, hacerlos esperar en fila es un desperdicio. Y si lo único compartido es un número, un candado es demasiado. Para esos dos casos hay herramientas especiales.

## `RwLock`: muchos leen, uno escribe

`RwLock<T>` (*read-write lock*) sigue la misma regla que los préstamos de Rust, pero comprobada al ejecutar:

- `read()` da acceso de lectura. **Muchos** threads pueden leer a la vez.
- `write()` da acceso de escritura, y solo cuando **nadie** más está leyendo ni escribiendo.

```rust
use std::sync::RwLock;
use std::thread;

fn main() {
    let map = RwLock::new(vec!["puerta", "torre", "foso"]);

    thread::scope(|s| {
        for scout in 1..=3 {
            let map = &map;
            s.spawn(move || {
                let places = map.read().unwrap();
                println!("explorador {scout} conoce {} lugares", places.len());
            });
        }
    });

    map.write().unwrap().push("mazmorra");
    println!("{:?}", map.read().unwrap());
}
```

Los tres exploradores leen el mapa a la vez, sin esperar unos a otros. El `write()` del final espera a que no quede ningún lector.

¿Cuándo usar `RwLock` en vez de `Mutex`? Cuando las lecturas son **muchas** y las escrituras **pocas**: una configuración, una caché, una tabla de precios. Si se escribe a menudo, `Mutex` es más simple y suele ir igual de bien.

## Tipos atómicos: números sin candado

Los tipos de `std::sync::atomic`, como `AtomicU32`, `AtomicUsize` o `AtomicBool`, son números que se pueden cambiar desde varios threads **sin candado**. El procesador tiene instrucciones especiales para leer, sumar y escribir en un solo paso que nadie puede interrumpir:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let arrows = AtomicUsize::new(0);

    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..250 {
                    arrows.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });

    println!("flechas disparadas: {}", arrows.load(Ordering::Relaxed)); // 1000
}
```

Como `Mutex`, cambian con solo `&self`: son otra forma de mutabilidad interior. Los métodos más usados:

| Método | Qué hace |
| --- | --- |
| `load(ord)` | Lee el valor. |
| `store(v, ord)` | Escribe un valor. |
| `fetch_add(n, ord)` | Suma `n` y devuelve el valor **de antes**. |
| `fetch_sub(n, ord)` | Resta `n` y devuelve el valor de antes. |
| `swap(v, ord)` | Pone `v` y devuelve el de antes. |

## ¿Y ese `Ordering`?

Cada operación atómica lleva un `Ordering`, que le dice al procesador cuánto debe respetar el orden de **las demás** operaciones de memoria alrededor. Es un tema profundo, pero para empezar basta con esto:

- `Ordering::Relaxed`: para contadores y estadísticas, donde solo importa el número final. Es el más rápido.
- `Ordering::SeqCst`: el más estricto, todas las operaciones se ven en el mismo orden desde todos los threads. Si dudas, usa este.

Cuando un atómico se usa para **avisar** de que otros datos están listos (una bandera de «terminado»), el orden importa de verdad; ahí `SeqCst` es lo seguro.

## Atómicos globales

Un atómico se puede guardar en una `static`, porque cambia con `&self` y es `Sync`. Así tienes un contador global sin `Arc` ni `Mutex`:

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

static NEXT_TICKET: AtomicU32 = AtomicU32::new(1);

fn take_ticket() -> u32 {
    NEXT_TICKET.fetch_add(1, Ordering::Relaxed)
}

fn main() {
    let mut tickets: Vec<u32> = thread::scope(|s| {
        let handles: Vec<_> = (0..5).map(|_| s.spawn(take_ticket)).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    tickets.sort();
    println!("{tickets:?}"); // [1, 2, 3, 4, 5]
}
```

Cada thread recibe un número distinto: `fetch_add` nunca da el mismo valor a dos threads.

## ¿Atómico o `Mutex`?

Un atómico sirve para **un solo número** (o bool). En cuanto necesites cambiar dos cosas juntas (restar de una cuenta y sumar a otra), dos atómicos no bastan: entre una operación y otra, otro thread podría ver el estado a medias. Para eso, `Mutex`.

## Misión

Una pregunta, un contador atómico por completar y la configuración del castillo, leída por muchos y escrita por pocos.
