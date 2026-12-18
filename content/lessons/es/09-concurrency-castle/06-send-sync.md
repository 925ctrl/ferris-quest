---
title: "Send y Sync"
summary: "Los dos traits que deciden qué puede cruzar entre threads, y por qué el compilador te protege."
zone: 9
order: 6
xp: 70
exercises: [send-quiz, sync-quiz, send-port]
---

Ya has visto al compilador rechazar un `Rc` dentro de `thread::spawn`. ¿Cómo lo sabe? No hay ninguna regla especial para `Rc` en el compilador: todo sale de dos traits muy pequeños, **`Send`** y **`Sync`**. Entenderlos es entender por qué en Rust se dice que la concurrencia es *intrépida* (*fearless concurrency*): los errores típicos de los threads no llegan a compilar.

## `Send`: se puede mover a otro thread

Un tipo es `Send` si es seguro **pasar su propiedad** a otro thread. Casi todo lo es: números, `String`, `Vec<T>` (si `T` es `Send`), `Box<T>`, `Arc<T>`, `Mutex<T>`...

`Rc<T>` **no** es `Send`: si un thread se llevara un clon, los dos podrían tocar la cuenta de dueños a la vez. Por eso `thread::spawn` exige que la closure y todo lo que captura sean `Send`, y por eso tu `Rc` no pasaba.

`mpsc::Sender::send` también lo exige: solo se puede enviar por un canal lo que es `Send`.

## `Sync`: se puede compartir entre threads

Un tipo es `Sync` si es seguro que **varios threads lo usen a la vez a través de referencias** `&T`. Dicho de otra forma: `T` es `Sync` si `&T` es `Send`.

- Los números, `String`, `Vec`... son `Sync`: con un `&` solo se puede leer, y leer a la vez no hace daño.
- `RefCell<T>` **no** es `Sync`: con un `&RefCell` se puede escribir (`borrow_mut`), y su cuenta de préstamos no está preparada para threads. `Cell<T>` tampoco.
- `Mutex<T>` **sí** es `Sync` (si `T` es `Send`): con un `&Mutex` también se puede escribir, pero el candado garantiza que sea por turnos.

Por eso, aunque `thread::scope` deja tomar prestado, no deja compartir un `RefCell`:

```rust compile_fail=E0277
use std::cell::RefCell;
use std::thread;

fn main() {
    let log = RefCell::new(Vec::new());
    thread::scope(|s| {
        s.spawn(|| log.borrow_mut().push("norte"));
        s.spawn(|| log.borrow_mut().push("sur"));
    });
    println!("{:?}", log.borrow());
}
```

El error dice que `RefCell<Vec<&str>>` `cannot be shared between threads safely`. La solución es cambiar la pieza que no es para threads por la que sí lo es:

```rust
use std::sync::Mutex;
use std::thread;

fn main() {
    let log = Mutex::new(Vec::new());
    thread::scope(|s| {
        s.spawn(|| log.lock().unwrap().push("norte"));
        s.spawn(|| log.lock().unwrap().push("sur"));
    });
    let mut entries = log.into_inner().unwrap();
    entries.sort();
    println!("{entries:?}"); // ["norte", "sur"]
}
```

## La tabla de equivalencias

Para casi cada herramienta de un solo thread hay una hermana para varios:

| Un solo thread | Varios threads |
| --- | --- |
| `Rc<T>` | `Arc<T>` |
| `RefCell<T>` | `Mutex<T>` (o `RwLock<T>`, próxima lección) |
| `Cell<u32>` | `AtomicU32` (próxima lección) |
| `Rc<RefCell<T>>` | `Arc<Mutex<T>>` |

Las de la izquierda son más ligeras. Úsalas mientras no haya threads; si un día los hay, el compilador te avisará de lo que hay que cambiar.

## Traits automáticos

No hace falta escribir `impl Send for ...`: `Send` y `Sync` son **traits automáticos**. El compilador los pone él solo a tus structs y enums si **todos sus campos** los tienen. Un struct con un campo `Rc` deja de ser `Send`; uno con un `Arc<Mutex<...>>` lo es. Por eso el `Scoreboard` de la lección anterior se podía mover a los threads sin decir nada.

Puedes comprobar si un tipo es `Send` o `Sync` con una función genérica que no hace nada, pero cuyo límite el compilador comprueba:

```rust
use std::sync::{Arc, Mutex};

fn must_be_send<T: Send>() {}
fn must_be_sync<T: Sync>() {}

#[allow(dead_code)]
struct Garrison {
    soldiers: Arc<Mutex<Vec<String>>>,
    gate_open: bool,
}

fn main() {
    must_be_send::<Garrison>();
    must_be_sync::<Garrison>();
    must_be_send::<Vec<String>>();
    println!("todo compila: Garrison es Send y Sync");
}
```

Escribir `impl Send` a mano solo es posible con `unsafe`, y es una promesa que el compilador no puede comprobar. Lo verás en la Mazmorra Unsafe; en el código normal, nunca hace falta.

## Misión

Dos preguntas y un registro de guardia que hay que preparar para los threads.
