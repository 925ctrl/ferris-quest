---
title: "Llamar a C"
summary: "FFI: declarar funciones de C con unsafe extern, los tipos c_int y c_char, y pasar textos con CString y CStr."
zone: 11
order: 8
xp: 80
exercises: [ffi-quiz, ffi-fill, libc-wrappers]
---

Hay décadas de bibliotecas escritas en C: compresión, criptografía, bases de datos, el propio sistema operativo. Rust puede llamarlas directamente, sin capas intermedias, a través de la **FFI** (*Foreign Function Interface*). Es uno de los usos más comunes de `unsafe`.

## Declarar funciones de C

Para llamar a una función de C, primero hay que decirle a Rust que existe y cuál es su firma, en un bloque `unsafe extern "C"`. Todo programa de Rust ya enlaza con la biblioteca estándar de C (*libc*), así que sus funciones están disponibles:

```rust
use std::ffi::c_int;

unsafe extern "C" {
    fn abs(x: c_int) -> c_int;
}

fn main() {
    // SAFETY: `abs` accepts any int (except the minimum, which overflows).
    let distance = unsafe { abs(-42) };
    println!("{distance}");
}
```

- `"C"` es la **ABI**: el convenio de cómo se pasan los argumentos y el resultado entre funciones. C tiene el suyo, y Rust (que no promete ninguno) se adapta cuando se lo pides.
- El bloque es `unsafe extern` porque Rust **no puede comprobar** que la firma que escribes sea la de verdad. Si declaras mal un tipo, el resultado es UB. Por eso, en la práctica, estas declaraciones se generan automáticamente con **bindgen** a partir de las cabeceras `.h` de C.
- `c_int` es "el `int` de C en esta plataforma". En `std::ffi` hay uno para cada tipo de C: `c_char`, `c_long`, `c_double`...
- Para enlazar con otra biblioteca se añade `#[link(name = "z")]` encima del bloque (o se configura en un *build script*); libc no lo necesita.

## Funciones `safe` dentro del bloque

Llamar a una función declarada en un `unsafe extern` es `unsafe`, porque C no tiene las garantías de Rust. Pero si **revisas** una función y ves que es segura para cualquier argumento, puedes marcarla `safe fn`, y entonces se llama sin `unsafe`:

```rust
use std::ffi::c_int;

unsafe extern "C" {
    safe fn toupper(c: c_int) -> c_int;
}

fn shout(text: &str) -> String {
    text.bytes().map(|b| toupper(b.into()) as u8 as char).collect()
}

fn main() {
    println!("{}", shout("al ataque"));
}
```

`toupper` acepta cualquier carácter y nunca toca memoria, así que es una buena candidata. (Para texto real usa `to_uppercase` de Rust, que entiende Unicode; `toupper` solo conoce ASCII.)

## Textos: CString y CStr

Los textos son la parte delicada. Un `&str` de Rust es un puntero **y una longitud**, y puede contener el byte 0. En C, un texto es solo un puntero a bytes que terminan en un 0 (*nul*). Para cruzar la frontera hay dos tipos:

| Tipo | Es como | Para |
| --- | --- | --- |
| `CString` | `String` | crear en Rust un texto que se pasa a C (añade el 0 final) |
| `CStr` | `&str` | leer en Rust un texto que viene de C (o un literal `c"..."`) |

```rust
use std::ffi::{CStr, CString, c_char};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

fn main() {
    let name = CString::new("Ferris").expect("no interior nul bytes");
    // SAFETY: `name` is a valid nul-terminated string and stays alive during the call.
    let len = unsafe { strlen(name.as_ptr()) };
    println!("{len}"); // 6

    let literal: &CStr = c"mazmorra";
    // SAFETY: a C string literal is always valid and nul-terminated.
    println!("{}", unsafe { strlen(literal.as_ptr()) }); // 8

    println!("{:?}", CString::new("a\0b").is_err()); // true
}
```

- `CString::new` falla si el texto tiene un 0 en medio, porque C lo tomaría como el final.
- `as_ptr()` da el `*const c_char` que espera C.
- `c"..."` es un literal de texto de C: un `&CStr` con el 0 ya puesto.

## La trampa del puntero colgante

Este es **el** error clásico de FFI. ¿Ves el problema?

```text
let ptr = CString::new("Ferris").unwrap().as_ptr();
let len = unsafe { strlen(ptr) };
```

El `CString` es un temporal: se libera al final de la primera línea, y `ptr` queda apuntando a memoria liberada. Leerlo es UB, aunque a veces "funcione". En un caso tan directo como este el compilador te avisa:

```text
warning: this creates a dangling pointer because temporary `CString` is dropped at end of statement
  = help: bind the `CString` to a variable such that it outlives the pointer returned by `as_ptr`
```

Pero los punteros crudos no tienen lifetime, así que en cuanto el puntero pasa por una función o un struct, el aviso desaparece. La regla: guarda el `CString` en una variable que viva **mientras** C use el puntero, como en el ejemplo anterior.

## Leer textos que vienen de C

Cuando una función de C te devuelve un `*const c_char`, lo conviertes con `CStr::from_ptr` y luego a texto de Rust:

```rust
use std::ffi::{CStr, c_char};

unsafe extern "C" {
    fn strchr(s: *const c_char, c: i32) -> *const c_char;
}

fn after_at(email: &CStr) -> Option<String> {
    // SAFETY: `email` is a valid C string; strchr returns null or a pointer inside it.
    let found = unsafe { strchr(email.as_ptr(), b'@'.into()) };
    if found.is_null() {
        return None;
    }
    // SAFETY: `found` points inside `email`, which is nul-terminated and still alive.
    let rest = unsafe { CStr::from_ptr(found) };
    Some(rest.to_string_lossy().into_owned())
}

fn main() {
    println!("{:?}", after_at(c"ferris@rust.dev")); // Some("@rust.dev")
    println!("{:?}", after_at(c"sin arroba")); // None
}
```

`to_string_lossy` convierte los bytes a texto, cambiando por `�` lo que no sea UTF-8 válido (C no garantiza UTF-8). Y fíjate en la forma de la función: **por fuera** es segura y recibe tipos de Rust; **por dentro** hace las llamadas `unsafe` con su justificación. Es la abstracción segura de la lección 6 aplicada a C, y así se escriben los *wrappers* de bibliotecas de C.

## Misión

Una pregunta sobre CString, unos huecos en una declaración `extern` y tres wrappers seguros sobre funciones de libc.
