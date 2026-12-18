---
title: "Threads"
summary: "Hacer varias cosas a la vez con thread::spawn, esperar con join y recoger resultados."
zone: 9
order: 1
xp: 60
exercises: [thread-quiz, thread-fill, thread-sum]
---

Bienvenido al Castillo de la Concurrencia. Hasta ahora tus programas hacían una cosa detrás de otra, en una sola línea de ejecución. Pero tu ordenador tiene varios núcleos y puede trabajar en varias cosas **a la vez**. Cada una de esas líneas de ejecución se llama **thread** (hilo).

## `thread::spawn`

`std::thread::spawn` recibe una closure y la ejecuta en un thread nuevo, en paralelo con el que la lanzó:

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let guard = thread::spawn(|| {
        for i in 1..=3 {
            println!("guardia: ronda {i}");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..=3 {
        println!("rey: audiencia {i}");
        thread::sleep(Duration::from_millis(1));
    }

    guard.join().unwrap();
}
```

Si lo ejecutas varias veces, las líneas del guardia y del rey salen **mezcladas, y no siempre en el mismo orden**. Es lo primero que hay que aceptar con los threads: el sistema operativo decide cuándo trabaja cada uno, y tú no controlas ese reparto.

`thread::sleep` duerme el thread actual un rato. Aquí solo sirve para que se note la mezcla.

## `join`: esperar a que termine

`spawn` devuelve un `JoinHandle`. Su método `join()` **espera** a que el thread termine. Es importante: cuando `main` acaba, el programa entero acaba, y los threads que sigan trabajando se cortan a medias. Sin el `join` del final, el guardia podría no terminar sus rondas.

`join()` devuelve un `Result`: `Err` si el thread terminó con un panic. Un panic en un thread no tumba el programa entero; solo ese thread, y quien hace `join` se entera.

## Threads que devuelven un valor

La closure puede devolver un valor, y `join()` te lo da dentro del `Ok`:

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        let mut total: u64 = 0;
        for n in 1..=1_000 {
            total += n;
        }
        total
    });

    // Mientras tanto, main puede hacer otras cosas...
    println!("main sigue trabajando");

    let total = handle.join().unwrap();
    println!("el thread calculó {total}"); // 500500
}
```

## Muchos threads

Lo normal es lanzar varios, guardar sus handles en un `Vec` y esperarlos todos después:

```rust
use std::thread;

fn main() {
    let mut handles = Vec::new();
    for tower in 1..=4 {
        handles.push(thread::spawn(move || tower * 100));
    }

    let results: Vec<u32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{results:?}"); // [100, 200, 300, 400]
}
```

Aunque los threads terminen en cualquier orden, los resultados salen ordenados: los recogemos en el orden en que guardamos los handles.

¿Y ese `move` delante de la closure? El thread se queda con una copia de `tower`. Lo vemos a fondo en la próxima lección.

## ¿Cuándo vale la pena?

Lanzar un thread cuesta algo de tiempo y memoria. Vale la pena para trabajos largos que se pueden repartir (procesar muchos archivos, cálculos grandes) o para esperar cosas lentas sin bloquear lo demás. Para sumar diez números, un thread es más lento que hacerlo directamente.

## Misión

Una pregunta, un hueco por completar y una suma repartida entre varios threads.
