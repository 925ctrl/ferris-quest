---
title: "Memoria y layout"
summary: "Cuánto ocupan tus tipos: size_of, el relleno, los nichos de Option y por qué hay que encoger las variantes grandes de un enum."
zone: 12
order: 3
xp: 80
exercises: [layout-quiz, layout-fill, slim-enum]
---

Los procesadores modernos son rapidísimos haciendo cuentas y lentos trayendo datos de la memoria. Por eso, en el código que más trabaja, **cuánto ocupan** tus datos y **cómo están colocados** importa tanto como el algoritmo. Rust te deja ver y controlar esas dos cosas.

## `size_of`

`std::mem::size_of::<T>()` da los bytes que ocupa un valor de tipo `T` (está en el prelude, así que basta con `size_of`):

```rust
fn main() {
    println!("u8: {}", size_of::<u8>());
    println!("u64: {}", size_of::<u64>());
    println!("char: {}", size_of::<char>());
    println!("(u8, u32): {}", size_of::<(u8, u32)>());
    println!("String: {}", size_of::<String>());
    println!("Vec<u8>: {}", size_of::<Vec<u8>>());
    println!("&str: {}", size_of::<&str>());
}
```

Fíjate en dos cosas. `(u8, u32)` ocupa 8, no 5. Y un `String` ocupa lo mismo tenga el texto que tenga: es un puntero, una capacidad y una longitud (24 bytes en un sistema de 64 bits). El texto vive en el heap, aparte.

## Alineación y relleno

Cada tipo tiene una **alineación**: un `u32` tiene que empezar en una dirección múltiplo de 4. Para cumplirlo, el compilador mete **relleno** (*padding*): bytes vacíos entre campos. Rust, a diferencia de C, puede **reordenar** los campos de un struct para que sobre el menor relleno posible:

```rust
struct Rust {
    a: u8,
    b: u32,
    c: u8,
}

#[repr(C)]
struct LikeC {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    assert_eq!(size_of::<Rust>(), 8);
    assert_eq!(size_of::<LikeC>(), 12);
    let r = Rust { a: 1, b: 2, c: 3 };
    let c = LikeC { a: 1, b: 2, c: 3 };
    println!("{} {}", r.a + r.c + r.b as u8, c.a + c.c + c.b as u8);
}
```

Con `#[repr(C)]` (que viste en la mazmorra) los campos van en el orden escrito: `a`, 3 bytes de relleno, `b`, `c` y otros 3 de relleno para que el siguiente elemento de un array quede alineado. Sin él, Rust coloca `b` primero y los dos `u8` juntos. Por eso **no** debes contar con el orden de los campos en memoria salvo que uses `#[repr(C)]`.

## Nichos: `Option` gratis

Un `Option<T>` necesita guardar si es `Some` o `None`. Pero si `T` tiene valores imposibles, Rust usa uno de ellos para `None`, y el `Option` no ocupa nada más. Es la **optimización de nicho**:

```rust
use std::num::NonZeroU32;

fn main() {
    assert_eq!(size_of::<Option<&u8>>(), size_of::<&u8>());
    assert_eq!(size_of::<Option<Box<u64>>>(), size_of::<Box<u64>>());
    assert_eq!(size_of::<Option<NonZeroU32>>(), 4);
    assert_eq!(size_of::<Option<u32>>(), 8);
    println!("los nichos funcionan");
}
```

Una referencia o un `Box` nunca son nulos, así que el nulo representa `None`. `NonZeroU32` nunca vale 0, así que el 0 representa `None`. Un `u32` normal puede valer cualquier cosa, así que `Option<u32>` necesita espacio extra (y con la alineación, sube a 8). Esto también se aplica a tus enums: un `bool` o un enum pequeño dejan nichos que Rust aprovecha.

## Un enum ocupa lo que su variante más grande

Un enum guarda una variante a la vez, así que ocupa lo que la **más grande**, más la etiqueta. Si una variante rara es enorme, todas pagan:

```rust
enum Fat {
    Ping,
    Snapshot([u8; 1024]),
}

enum Slim {
    Ping,
    Snapshot(Box<[u8; 1024]>),
}

fn fat_bytes(message: &Fat) -> usize {
    match message {
        Fat::Ping => 0,
        Fat::Snapshot(data) => data.len(),
    }
}

fn slim_bytes(message: &Slim) -> usize {
    match message {
        Slim::Ping => 0,
        Slim::Snapshot(data) => data.len(),
    }
}

fn main() {
    println!("Fat: {} bytes", size_of::<Fat>());
    println!("Slim: {} bytes", size_of::<Slim>());
    let fat = [Fat::Ping, Fat::Snapshot([0; 1024])];
    let slim = [Slim::Ping, Slim::Snapshot(Box::new([0; 1024]))];
    let fat_total: usize = fat.iter().map(fat_bytes).sum();
    let slim_total: usize = slim.iter().map(slim_bytes).sum();
    assert_eq!(fat_total, slim_total);
}
```

Un `Vec<Fat>` con un millón de `Ping` ocuparía un gigabyte; un `Vec<Slim>`, 8 megabytes. Meter la variante grande en un `Box` la mueve al heap y deja en el enum solo un puntero. Clippy tiene un aviso para esto: `large_enum_variant`.

## Datos juntos, recorridos rápidos

La memoria se trae a la caché del procesador en bloques de 64 bytes. Recorrer un `Vec<u32>` es rapidísimo porque cada bloque trae 16 números útiles. Recorrer un `Vec<Box<u32>>` obliga a saltar a una dirección distinta por cada elemento. De ahí salen dos consejos:

- Prefiere `Vec<T>` a `Vec<Box<T>>` y a las listas enlazadas, salvo que tengas un motivo.
- Si un bucle caliente solo mira **un** campo de un struct grande, guardar ese campo en su propio `Vec` (*struct of arrays*) en vez de un `Vec` de structs completos hace que cada bloque de caché traiga solo datos útiles.

Como siempre: esto se hace cuando el profiler lo pide, no por defecto.

## Misión

Una pregunta sobre nichos, unos huecos con `size_of` y un enum que tienes que adelgazar sin cambiar lo que hace.
