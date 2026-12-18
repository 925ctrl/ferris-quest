---
title: "Abstracciones seguras"
summary: "Encerrar unsafe dentro de funciones seguras: split_at_mut por dentro, invariantes y cuándo una API es unsound."
zone: 11
order: 6
xp: 80
exercises: [sound-quiz, split-fill, pair-mut]
---

La biblioteca estándar está llena de `unsafe`: `Vec`, `String`, `HashMap`, `Rc`, `Mutex`... Y sin embargo tú los usas sin escribir `unsafe` jamás. El truco es la **abstracción segura**: un poco de código `unsafe`, bien escondido dentro de una función o un tipo cuya API pública es segura y **no puede** causar UB, se use como se use.

## `split_at_mut` por dentro

Quieres dos `&mut` a las dos mitades de un slice. Con referencias normales, el borrow checker no te deja: ve dos préstamos mutables del mismo slice y no sabe que no se solapan.

```rust compile_fail=E0499
fn split_halves(values: &mut [u32], mid: usize) -> (&mut [u32], &mut [u32]) {
    (&mut values[..mid], &mut values[mid..])
}

fn main() {
    let mut row = [1, 2, 3, 4];
    let (left, right) = split_halves(&mut row, 2);
    left[0] = right[0];
}
```

Pero **nosotros** sabemos que es correcto: las dos mitades no comparten ningún elemento. Así lo hace la biblioteca estándar, con punteros crudos:

```rust
use std::slice;

fn split_halves(values: &mut [u32], mid: usize) -> (&mut [u32], &mut [u32]) {
    let len = values.len();
    assert!(mid <= len, "mid out of bounds");
    let ptr = values.as_mut_ptr();
    // SAFETY: `mid <= len`, so both ranges are inside `values` and do not overlap.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut row = [1, 2, 3, 4];
    let (left, right) = split_halves(&mut row, 2);
    left[0] = right[0];
    right[1] = 40;
    println!("{row:?}"); // [3, 2, 3, 40]
}
```

- `slice::from_raw_parts_mut(ptr, len)` crea un `&mut [T]` a partir de un puntero y una longitud. Es `unsafe` porque el compilador no puede saber si esos `len` elementos existen ni si alguien más los está usando.
- El `assert!` es la clave: garantiza que `mid` está dentro del slice **antes** de entrar en `unsafe`. Sin él, `split_halves(&mut row, 10)` crearía un slice que se sale de la memoria: UB desde una función segura.
- Los dos slices que devolvemos toman prestado `values` (por las reglas de elisión de lifetimes), así que el borrow checker sigue protegiendo al que llama: mientras existan `left` y `right`, no puede tocar `row`.

En tu código real, usa `values.split_at_mut(mid)` de la biblioteca estándar, que hace exactamente esto.

## Invariantes

Una abstracción segura se apoya en **invariantes**: condiciones que el tipo garantiza siempre. Por ejemplo, un `Vec` garantiza que sus primeros `len` elementos están inicializados y que `len <= capacity`. Su código `unsafe` confía en eso, y el resto de su API (que es segura) nunca permite romperlo.

Por eso los campos de los tipos con `unsafe` dentro son **privados**: si cualquiera pudiera escribir `v.len = 1000`, el invariante caería.

```rust
pub struct Ring {
    slots: [u8; 4],
    start: usize, // invariant: always < 4
}

impl Ring {
    pub fn new() -> Ring {
        Ring { slots: [0; 4], start: 0 }
    }

    pub fn rotate(&mut self) {
        self.start = (self.start + 1) % 4; // keeps the invariant
    }

    pub fn front(&self) -> u8 {
        // SAFETY: `start < 4` always holds, so the index is in bounds.
        unsafe { *self.slots.get_unchecked(self.start) }
    }
}

fn main() {
    let mut ring = Ring::new();
    ring.rotate();
    println!("{}", ring.front());
}
```

`get_unchecked` es la versión de `slots[i]` que no comprueba el índice. Solo es correcta porque `start` es privado y todos los métodos lo mantienen por debajo de 4. (En la práctica, el compilador suele eliminar la comprobación de `slots[i]` por su cuenta; mide antes de cambiar uno por otro.)

## Sound y unsound

Una función segura es **sound** si ningún uso posible desde código seguro puede causar UB. Si existe aunque sea una forma, es **unsound**, y eso es un error grave, aunque "en la práctica nadie la llame así".

Esta función es unsound:

```rust
pub fn read_any(ptr: *const u32) -> u32 {
    // NOT sound: nothing guarantees that `ptr` is valid.
    unsafe { *ptr }
}
```

Se puede llamar desde código seguro con `read_any(std::ptr::null())`, y eso es UB. Hay dos arreglos: marcarla `unsafe fn` (y documentar en `# Safety` qué debe cumplir quien la llama) o cambiar su firma para que solo acepte cosas válidas, como un `&u32`.

La pregunta que tienes que hacerte en cada abstracción es: **¿hay alguna forma, desde código seguro, de romper lo que mi `unsafe` da por hecho?** Índices fuera de rango, slices vacíos, el mismo elemento dos veces, valores que se sueltan antes de tiempo, panics a mitad de camino...

## Misión

Una pregunta sobre funciones unsound, unos huecos en `split_halves` y una función que da dos `&mut` a dos elementos de un slice.
