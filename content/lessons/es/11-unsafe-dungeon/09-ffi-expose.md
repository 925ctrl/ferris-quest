---
title: "Rust para C"
summary: "El camino de vuelta: funciones extern \"C\" escritas en Rust, callbacks, structs #[repr(C)] y handles opacos con Box::into_raw."
zone: 11
order: 9
xp: 80
exercises: [repr-quiz, callback-fill, tally-handle]
---

La FFI funciona en las dos direcciones. Además de llamar a C desde Rust, puedes escribir funciones en Rust que C (o Python, Swift, Node...) llame como si fueran de C. Así es como muchos proyectos reescriben poco a poco partes de un programa en Rust sin tirar el resto.

## Funciones `extern "C"` en Rust

Una función normal de Rust usa la ABI de Rust, que no es estable. Para que C pueda llamarla, se escribe `extern "C" fn`:

```rust
use std::ffi::c_int;

/// Doubles a number. Callable from C as `int fq_double(int x);`.
#[unsafe(no_mangle)]
pub extern "C" fn fq_double(x: c_int) -> c_int {
    x.wrapping_mul(2)
}

fn main() {
    println!("{}", fq_double(21));
}
```

- `#[unsafe(no_mangle)]` le dice al compilador que no cambie el nombre de la función (Rust normalmente lo "decora" para distinguir funciones con el mismo nombre en distintos módulos). Así C la encuentra como `fq_double`. Es un atributo `unsafe` porque dos funciones con el mismo nombre en todo el programa serían UB: tú garantizas que el nombre es único. Por eso se suele poner un prefijo, como `fq_`.
- Para que C la use, el crate se compila como biblioteca dinámica o estática de C, con `crate-type = ["cdylib"]` o `["staticlib"]` en la sección `[lib]` del `Cargo.toml`. La herramienta **cbindgen** genera el `.h` para C a partir de tu código.
- Un `panic!` no puede cruzar a C: si una función `extern "C"` hace panic, el programa **aborta**. En una API para C, devuelve códigos de error en vez de hacer panic.

## Callbacks: C llama a tu código

Muchas funciones de C reciben un puntero a función para llamarlo después. El ejemplo clásico es `qsort`, que ordena cualquier array usando la función de comparación que le pases. Esa función tiene que ser `extern "C"`:

```rust
use std::ffi::{c_int, c_void};

unsafe extern "C" {
    fn qsort(
        base: *mut c_void,
        count: usize,
        size: usize,
        compare: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

extern "C" fn by_value(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: qsort only passes pointers to elements of our [i32] array.
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    a.cmp(&b) as c_int
}

fn main() {
    let mut loot = [40, 7, 23, 1];
    // SAFETY: `loot` has `loot.len()` elements of `size_of::<i32>()` bytes, and `by_value` compares i32s.
    unsafe {
        qsort(loot.as_mut_ptr().cast(), loot.len(), size_of::<i32>(), by_value);
    }
    println!("{loot:?}"); // [1, 7, 23, 40]
}
```

- `c_void` es el `void` de C: `*mut c_void` es "un puntero a algo cualquiera". `cast()` convierte un puntero en otro del mismo tipo de mutabilidad.
- `a.cmp(&b) as c_int` aprovecha que `Ordering` vale -1, 0 o 1: justo lo que espera `qsort`.
- La comparación es `extern "C" fn` aunque esté escrita en Rust. Un puntero a una función normal de Rust no encajaría con el tipo.

## Structs `#[repr(C)]`

Rust reordena los campos de un struct como le conviene para ahorrar memoria; C los pone en el orden en que se declaran. Para pasar un struct entre los dos, se marca `#[repr(C)]`, y entonces su memoria queda exactamente como en C:

```rust
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[unsafe(no_mangle)]
pub extern "C" fn fq_midpoint(a: Point, b: Point) -> Point {
    Point { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0 }
}

fn main() {
    let mid = fq_midpoint(Point { x: 0.0, y: 0.0 }, Point { x: 4.0, y: 2.0 });
    println!("{mid:?}");
}
```

Solo los tipos con representación conocida cruzan bien: números, punteros, structs y enums `#[repr(C)]`. Un `String`, un `Vec` o un `&str` no tienen equivalente en C.

## Handles opacos

¿Y si quieres darle a C un objeto de Rust complejo, con un `Vec` o un `HashMap` dentro? Se le da un **handle opaco**: un puntero que C guarda y te devuelve, pero nunca mira por dentro. El patrón usa `Box`:

- `Box::into_raw(Box::new(valor))` mueve el valor al heap y te da un `*mut T`, **sin** liberarlo. Desde ese momento, el valor es responsabilidad de quien tiene el puntero.
- `Box::from_raw(ptr)` hace lo contrario: recupera el `Box`, que al soltarse libera el valor. Se llama una sola vez, en la función de liberar.

```rust
pub struct Inventory {
    items: Vec<String>,
}

#[unsafe(no_mangle)]
pub extern "C" fn fq_inventory_new() -> *mut Inventory {
    Box::into_raw(Box::new(Inventory { items: Vec::new() }))
}

/// # Safety
///
/// `inv` must come from `fq_inventory_new` and not have been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_inventory_add_torch(inv: *mut Inventory) {
    // SAFETY: the caller promises `inv` is a live inventory.
    let inv = unsafe { &mut *inv };
    inv.items.push(String::from("antorcha"));
}

/// # Safety
///
/// `inv` must be null or come from `fq_inventory_new`. It must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fq_inventory_free(inv: *mut Inventory) {
    if !inv.is_null() {
        // SAFETY: `inv` came from Box::into_raw and is freed only once.
        drop(unsafe { Box::from_raw(inv) });
    }
}

fn main() {
    let inv = fq_inventory_new();
    // SAFETY: `inv` is live until the free call, and is not used after it.
    unsafe {
        fq_inventory_add_torch(inv);
        println!("objetos: {}", (*inv).items.len());
        fq_inventory_free(inv);
    }
}
```

Fíjate en que las funciones que reciben el handle son `unsafe extern "C" fn`: no tienen forma de comprobar que el puntero sea válido, así que es responsabilidad de quien las llama. Y en que `free` acepta un puntero nulo sin hacer nada, como hace el `free` de C: es una cortesía habitual en las APIs para C.

## Misión

Una pregunta sobre `#[repr(C)]`, unos huecos en un callback para `qsort` y un contador que C puede crear, usar y liberar con un handle opaco.
