---
title: "static mut, traits unsafe y unions"
summary: "Los otros superpoderes: variables globales mutables, traits que prometen algo y unions; y qué cuenta como comportamiento indefinido."
zone: 11
order: 7
xp: 80
exercises: [ub-quiz, static-quiz, union-bits]
---

Ya conoces dos superpoderes de `unsafe`: los punteros crudos y las funciones `unsafe`. Quedan tres: `static mut`, los traits `unsafe` y las `union`. Y antes de usarlos, conviene saber exactamente qué es lo que **nunca** puede pasar.

## Qué es comportamiento indefinido

El compilador optimiza dando por hecho que ciertas cosas **jamás** ocurren. Si ocurren, el programa ya no tiene ningún significado: eso es el UB. Las más importantes:

- Desreferenciar un puntero nulo, colgante (a memoria liberada) o desalineado.
- Leer memoria sin inicializar.
- Romper las reglas de las referencias: un `&mut` que no es único, o modificar algo mientras existe un `&` a ello.
- Una carrera de datos: dos threads accediendo a lo mismo sin sincronizar, y al menos uno escribiendo.
- Crear un valor inválido: un `bool` que no es ni 0 ni 1, un `char` fuera de Unicode, un enum con una variante que no existe.

Fíjate en que nada de esto es un error que "salta": el programa puede funcionar en tu máquina y fallar en otra, o con otra versión del compilador. Para cazarlo existe **Miri**, un intérprete que ejecuta tus tests y se detiene en cuanto detecta UB (`cargo +nightly miri test`). Si escribes `unsafe` de verdad, pásale Miri a tus tests.

## `static mut`

Una `static` es una variable global: existe durante todo el programa. Si es `static mut`, cualquier parte del código puede modificarla, desde cualquier thread, y por eso leerla o escribirla es `unsafe`:

```rust
static mut VISITS: u32 = 0;

fn visit() {
    // SAFETY: this program has a single thread, so nobody else touches VISITS at the same time.
    unsafe {
        VISITS += 1;
    }
}

fn main() {
    visit();
    visit();
    // SAFETY: same as above.
    let total = unsafe { VISITS };
    println!("visitas: {total}");
}
```

Incluso así, Rust te pone límites: en la edición 2024 está **prohibido** crear una referencia a un `static mut` (por ejemplo, con `println!("{}", VISITS)`, que toma `&VISITS`):

```text
error: creating a shared reference to mutable static
  = note: `#[deny(static_mut_refs)]` on by default
help: use `&raw const` instead to create a raw pointer
```

La verdad es que casi nunca necesitas `static mut`. Lo que ya conoces del castillo hace lo mismo **sin** `unsafe`:

```rust
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static VISITS: AtomicU32 = AtomicU32::new(0);
static GUESTBOOK: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn visit(name: &str) {
    VISITS.fetch_add(1, Ordering::Relaxed);
    GUESTBOOK.lock().unwrap().push(name.to_string());
}

fn main() {
    visit("Ferris");
    visit("Corro");
    println!("{} visitas: {:?}", VISITS.load(Ordering::Relaxed), GUESTBOOK.lock().unwrap());
}
```

Una `static` normal (sin `mut`) con un tipo que se sincroniza por dentro, como un atómico o un `Mutex`, es segura desde cualquier thread. Es la forma idiomática de tener estado global.

## Traits `unsafe`

Un trait se declara `unsafe trait` cuando implementarlo es una **promesa** que el compilador no puede comprobar, y otro código `unsafe` confía en esa promesa. Ya conoces dos: `Send` y `Sync`. El compilador los implementa solo cuando puede demostrarlo; si tu tipo tiene un puntero crudo dentro, no puede, y tienes que prometerlo tú:

```rust
use std::thread;

struct Beacon {
    ptr: *const u8, // raw pointers are neither Send nor Sync
}

impl Beacon {
    fn light(&self) -> u8 {
        // SAFETY: `ptr` always points to LIGHT, which lives forever and never changes.
        unsafe { *self.ptr }
    }
}

static LIGHT: u8 = 7;

// SAFETY: `ptr` always points to static data that is never modified.
unsafe impl Send for Beacon {}

fn main() {
    let beacon = Beacon { ptr: &LIGHT };
    let handle = thread::spawn(move || beacon.light());
    println!("{}", handle.join().unwrap());
}
```

También puedes declarar los tuyos. Este trait promete que el valor "todo ceros" es válido para el tipo, y una función segura se apoya en esa promesa:

```rust
use std::mem::MaybeUninit;

/// # Safety
///
/// A value of the type made only of zero bytes must be valid.
unsafe trait Zeroable: Sized {
    fn zeroed() -> Self {
        // SAFETY: the implementer promised that all-zero bytes are a valid value.
        unsafe { MaybeUninit::zeroed().assume_init() }
    }
}

// SAFETY: zero is a valid u32 and a valid f64.
unsafe impl Zeroable for u32 {}
// SAFETY: see above.
unsafe impl Zeroable for f64 {}

fn main() {
    println!("{} {}", u32::zeroed(), f64::zeroed());
}
```

`MaybeUninit<T>` es memoria para un `T` que todavía puede no ser válida; `assume_init` dice "ya lo es". Para una referencia, cero sería un puntero nulo, y para un `NonZeroU32` sería justo el valor prohibido: por eso este trait no puede implementarse para cualquier tipo, y por eso es `unsafe`.

## Unions

Una `union` se parece a un struct, pero todos sus campos **comparten la misma memoria**: guarda uno solo a la vez, y leerla como otro tipo reinterpreta los bytes. Escribir un campo es seguro; leer es `unsafe`, porque nadie sabe qué campo se escribió:

```rust
#[repr(C)]
union Rune {
    number: u32,
    bytes: [u8; 4],
}

fn main() {
    let rune = Rune { number: 1 };
    // SAFETY: both fields are 4 bytes of plain data, and any bytes are a valid [u8; 4].
    let bytes = unsafe { rune.bytes };
    let little_endian = bytes == [1, 0, 0, 0];
    println!("{bytes:?} (little endian: {little_endian})");
}
```

Las unions existen sobre todo para hablar con C, que las usa mucho. En código Rust normal, un `enum` hace lo mismo sabiendo siempre qué variante hay dentro, y sin `unsafe`. Y para convertir números de un tipo a otro, la biblioteca estándar ya tiene versiones seguras como `f32::to_bits` y `u32::to_le_bytes`.

## Misión

Dos preguntas sobre UB y estado global, y una union que convierte decimales en bits, junto con un contador global seguro.
