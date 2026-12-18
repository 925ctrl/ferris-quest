---
title: "Mutex<T>"
summary: "Datos compartidos que varios threads cambian por turnos, con lock y MutexGuard."
zone: 9
order: 4
xp: 70
exercises: [mutex-quiz, mutex-fill, mutex-tally]
---

Los canales son estupendos para pasar datos de un thread a otro. Pero a veces varios threads necesitan cambiar **el mismo** dato: el marcador de un torneo, el inventario del castillo. Las reglas del préstamo no dejan tener varios `&mut` a la vez... salvo que alguien ponga orden. Ese alguien es el **mutex**.

## Un candado para tus datos

`Mutex` viene de *mutual exclusion*: exclusión mutua. Un `Mutex<T>` guarda un valor `T` y solo deja que **un thread a la vez** lo use. Para usarlo hay que pedir la llave con `lock()`:

```rust
use std::sync::Mutex;

fn main() {
    let gold = Mutex::new(100);

    {
        let mut coins = gold.lock().unwrap();
        *coins += 50;
    } // aquí se suelta el candado

    println!("{:?}", gold.lock().unwrap()); // 150
}
```

- `lock()` **espera** hasta que el candado esté libre y entonces lo toma. Devuelve un `Result` (enseguida vemos por qué), por eso el `unwrap()`.
- Lo que da es un `MutexGuard`: funciona como un `&mut T` (con `*` llegas al valor) y mientras exista, nadie más puede entrar.
- El candado se suelta **solo**, cuando el guard sale de su ámbito. No hay que acordarse de abrirlo: Rust lo hace por ti con `Drop`, igual que libera memoria.

Fíjate en que `gold` no es `mut` y aun así cambia. Es mutabilidad interior, como con `RefCell`, pero preparada para threads: en vez de un panic cuando hay dos préstamos, el segundo thread **espera su turno**.

## Muchos threads, un contador

Con `thread::scope`, los threads pueden tomar prestado el mutex directamente:

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let visitors = Mutex::new(0);

    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..1_000 {
                    *visitors.lock().unwrap() += 1;
                }
            });
        }
    });

    println!("visitantes: {}", visitors.into_inner().unwrap()); // 8000
}
```

Siempre sale 8000. Sin el mutex, dos threads podrían leer el mismo valor a la vez, sumarle 1 los dos y escribir el mismo resultado, perdiendo una visita. Rust ni siquiera te deja escribir esa versión rota: sin mutex, no compila.

`into_inner()` saca el valor del mutex cuando ya nadie más lo usa (aquí, al terminar el scope).

## Candados cortos

Mientras un thread tiene el guard, los demás esperan. Por eso conviene tenerlo **el menor tiempo posible**:

```rust
use std::sync::Mutex;

fn slow_count(word: &str) -> usize {
    word.chars().filter(|c| "aeiou".contains(*c)).count()
}

fn main() {
    let scores = Mutex::new(Vec::new());
    let word = "fortaleza";

    // Mal: el cálculo lento se haría con el candado cogido.
    // let mut list = scores.lock().unwrap();
    // list.push(slow_count(word));

    // Bien: primero se calcula, y solo se bloquea para guardar.
    let score = slow_count(word);
    scores.lock().unwrap().push(score);

    println!("{:?}", scores.lock().unwrap());
}
```

Una expresión como `scores.lock().unwrap().push(score)` toma el candado y lo suelta al terminar esa misma línea. Si necesitas soltar un guard antes de que acabe su bloque, usa `drop(guard)`.

## Mutex envenenado

¿Y el `Result` de `lock()`? Si un thread hace panic **mientras tiene el candado**, el dato pudo quedarse a medio cambiar. El mutex queda marcado como **envenenado** (*poisoned*) y los siguientes `lock()` devuelven `Err` para avisar. Normalmente un `unwrap()` está bien: si otro thread falló a medias, lo prudente es parar.

## Un aviso: el abrazo mortal

Si un thread pide un candado que **él mismo** ya tiene, espera para siempre: nadie lo va a soltar. Es el caso más simple de **deadlock**, y Rust no lo detecta al compilar. Lo verás con calma en la lección de deadlocks; por ahora, la regla: no pidas `lock()` dos veces seguidas sin soltar el primero.

## Misión

Una pregunta, un hueco con el candado y el recuento de votos del castillo hecho por varios threads.
