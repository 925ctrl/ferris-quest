---
title: "unsafe y punteros crudos"
summary: "Qué permite unsafe (y qué no), los punteros crudos *const T y *mut T, y las funciones unsafe."
zone: 11
order: 5
xp: 80
exercises: [unsafe-quiz, rawptr-fill, rawptr-tools]
---

Todo lo que has escrito hasta ahora era Rust **seguro**: el compilador comprobaba que ninguna referencia queda colgando, que nadie escribe mientras otro lee y que no hay carreras de datos. Pero hay cosas correctas que el compilador no sabe comprobar: hablar con el hardware, llamar a una biblioteca escrita en C o construir estructuras de datos como `Vec`. Para eso existe `unsafe`.

## Qué significa `unsafe`

Un bloque `unsafe { ... }` no apaga el borrow checker ni los tipos. Solo desbloquea **cinco superpoderes** extra:

1. Desreferenciar un puntero crudo.
2. Llamar a una función `unsafe` (incluidas las de C).
3. Leer o modificar una variable `static mut`.
4. Implementar un trait `unsafe`.
5. Leer los campos de una `union`.

A cambio, **tú** prometes que lo que haces dentro es correcto. Si te equivocas, el resultado es *comportamiento indefinido* (*undefined behavior*, UB): el programa puede fallar, dar resultados absurdos o parecer que funciona hasta el peor momento. `unsafe` no significa "código peligroso"; significa "código que el compilador no puede verificar, así que lo verifica una persona".

## Punteros crudos

Ya conoces las referencias `&T` y `&mut T`, que siempre apuntan a algo válido. Los **punteros crudos** (*raw pointers*) son su versión sin garantías:

- `*const T`: puntero a un `T` que no se modifica a través de él.
- `*mut T`: puntero a un `T` que sí se puede modificar.

Pueden ser nulos, apuntar a memoria ya liberada o estar desalineados, y el compilador no comprueba cuántos apuntan al mismo sitio. **Crearlos es seguro**; lo que necesita `unsafe` es **desreferenciarlos**:

```rust
fn main() {
    let mut gold = 10;

    let read = &raw const gold;
    let write = &raw mut gold;
    println!("dirección: {read:?}");

    // SAFETY: `write` and `read` point to `gold`, which is alive and not borrowed elsewhere.
    unsafe {
        *write += 5;
        println!("oro: {}", *read);
    }
}
```

- `&raw const gold` y `&raw mut gold` crean punteros crudos directamente. También puedes convertir una referencia: `&gold as *const i32`.
- Aquí hay un puntero de lectura y otro de escritura al mismo valor a la vez. Con referencias sería imposible; con punteros crudos está permitido, y es tu responsabilidad usarlos bien.
- El comentario `// SAFETY:` explica **por qué** el bloque es correcto. Es la costumbre en todo el ecosistema de Rust: cada `unsafe` lleva su justificación.

## Puntero nulo y aritmética

Un puntero crudo puede ser nulo, y se comprueba con `is_null`. Con `add` se avanza `n` elementos (no bytes) desde un puntero:

```rust
use std::ptr;

fn main() {
    let chest = [3, 1, 4, 1, 5];
    let start: *const i32 = chest.as_ptr();

    // SAFETY: indices 0 and 4 are inside `chest`, which outlives the pointer.
    let (first, last) = unsafe { (*start, *start.add(4)) };
    println!("{first} ... {last}");

    let nothing: *const i32 = ptr::null();
    println!("¿nulo? {}", nothing.is_null());
}
```

`as_ptr()` da un puntero al primer elemento de un array, un slice o un `Vec`. `start.add(4)` apunta al quinto. Si te pasaras (`start.add(10)`) y lo leyeras, sería UB: nadie lo comprueba por ti.

## Funciones `unsafe`

Una función se marca `unsafe fn` cuando quien la llama tiene que cumplir alguna condición que el compilador no puede comprobar. Esa condición se documenta en una sección `# Safety`:

```rust
/// Reads the value at `ptr`.
///
/// # Safety
///
/// `ptr` must be non-null, aligned and point to a live `u32`.
unsafe fn read_coins(ptr: *const u32) -> u32 {
    // SAFETY: the caller promises that `ptr` is valid.
    unsafe { *ptr }
}

fn main() {
    let coins = 42;
    // SAFETY: `&coins` is a valid pointer to a live `u32`.
    let value = unsafe { read_coins(&coins) };
    println!("{value}");
}
```

Dos cosas que notar:

- Llamar a `read_coins` necesita `unsafe`. Pasar `&coins` donde se espera un `*const u32` funciona porque una referencia se convierte sola en puntero crudo.
- **Dentro** de una `unsafe fn` también hace falta un bloque `unsafe` para las operaciones peligrosas. Así cada operación tiene su propio `// SAFETY:` y queda claro qué parte es la delicada. En la edición 2024, olvidarlo da el aviso `unsafe_op_in_unsafe_fn`.

## Lo que `unsafe` no permite

Dentro de `unsafe` las reglas de las referencias **siguen vigentes**. Esto no compila, con `unsafe` o sin él:

```rust compile_fail=E0499
fn main() {
    let mut torch = 1;
    unsafe {
        let a = &mut torch;
        let b = &mut torch;
        *a += 1;
        *b += 1;
    }
}
```

`unsafe` solo añade los cinco superpoderes; todo lo demás se comprueba igual. Por eso el código `unsafe` bueno es **pequeño**: unas pocas líneas, bien justificadas, rodeadas de Rust seguro.

## Misión

Una pregunta sobre lo que desbloquea `unsafe`, unos huecos con punteros crudos y tres herramientas que trabajan con ellos.
