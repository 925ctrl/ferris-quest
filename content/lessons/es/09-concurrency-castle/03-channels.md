---
title: "Canales"
summary: "Threads que se comunican enviándose mensajes con mpsc::channel."
zone: 9
order: 3
xp: 70
exercises: [chan-quiz, chan-order, chan-scouts]
---

Hay un dicho famoso en el mundo de la concurrencia: *«no comuniques compartiendo memoria; comparte memoria comunicando»*. En lugar de que varios threads toquen los mismos datos, cada uno trabaja con lo suyo y **se envían mensajes**. En Rust, los mensajes viajan por **canales**.

## Un canal: un emisor y un receptor

`std::sync::mpsc::channel()` crea un canal y devuelve dos extremos: el **emisor** (`Sender`, que se suele llamar `tx`) y el **receptor** (`Receiver`, `rx`). Lo que se mete por `tx` sale por `rx`, en el mismo orden:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        tx.send(String::from("¡enemigos en el norte!")).unwrap();
    });

    let message = rx.recv().unwrap();
    println!("el rey recibe: {message}");
}
```

- `tx.send(valor)` envía. Devuelve `Err` si el receptor ya no existe (nadie escucha).
- `rx.recv()` **espera** hasta que llegue algo. Devuelve `Err` cuando ya no puede llegar nada más: todos los emisores han desaparecido.

`mpsc` significa *multiple producer, single consumer*: muchos emisores, un solo receptor.

## Enviar es regalar

`send` **mueve** el valor al canal. Después, el thread que lo envió ya no lo tiene. Es justo lo que hace seguros a los canales: un dato solo tiene un dueño a la vez, primero el emisor y luego el receptor.

```rust compile_fail=E0382
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let order = String::from("cerrad el puente");
        tx.send(order).unwrap();
        println!("enviado: {order}");
    });
    println!("{}", rx.recv().unwrap());
}
```

## El receptor como iterador

El receptor se puede recorrer con `for`: cada vuelta espera el siguiente mensaje, y el bucle **termina cuando todos los emisores se han soltado**:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for tower in ["norte", "sur", "este"] {
            tx.send(format!("torre {tower}: sin novedad")).unwrap();
        }
        // Aquí acaba la closure: `tx` se suelta y el canal se cierra.
    });

    for report in rx {
        println!("{report}");
    }
    println!("todas las torres han informado");
}
```

## Varios emisores

Para que varios threads envíen al mismo receptor, se **clona** el emisor, uno por thread:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for scout in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(scout * 10).unwrap();
        });
    }
    drop(tx); // ¡importante!

    let mut reports: Vec<u32> = rx.iter().collect();
    reports.sort();
    println!("{reports:?}"); // [10, 20, 30]
}
```

Fíjate en el `drop(tx)`. Cada thread tiene su clon y lo suelta al terminar, pero el `tx` original sigue vivo en `main`. Si no lo sueltas, el receptor cree que aún puede llegar algo y el `for` (o el `collect`) **espera para siempre**. Es el error más típico con canales.

Los mensajes de varios emisores llegan en el orden en que se enviaron, que depende de qué thread fue más rápido. Por eso aquí los ordenamos antes de imprimirlos.

## Más formas de recibir

- `rx.try_recv()` no espera: si no hay nada, devuelve un `Err` al momento. Sirve para mirar el buzón sin quedarse parado.
- `rx.recv_timeout(duración)` espera como mucho ese tiempo.
- `mpsc::sync_channel(n)` crea un canal con sitio para `n` mensajes: si se llena, `send` espera a que el receptor saque alguno. Así un emisor rápido no llena la memoria.

## Misión

Una pregunta, unas líneas que ordenar y los exploradores del castillo informando por canales.
