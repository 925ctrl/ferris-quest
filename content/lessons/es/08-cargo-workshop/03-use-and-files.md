---
title: "use, re-exportar y archivos"
summary: "Acortar rutas con use, publicar con pub use y repartir los módulos en archivos."
zone: 8
order: 3
xp: 60
exercises: [use-quiz, use-order, use-kitchen]
---

Escribir `crate::workshop::tools::hammer()` cada vez cansa. Con `use` traes un nombre a tu módulo una sola vez y después lo usas corto. Ya lo hacías con `use std::collections::HashMap;`: ahora lo harás con tus propios módulos.

## `use`: atajos para las rutas

```rust
mod workshop {
    pub mod tools {
        pub fn hammer() -> &'static str {
            "martillo"
        }

        pub fn saw() -> &'static str {
            "serrucho"
        }
    }
}

use workshop::tools;
use workshop::tools::saw;

fn main() {
    println!("{}", tools::hammer());
    println!("{}", saw());
}
```

`use` no copia nada ni cambia la visibilidad: solo crea un **atajo** en el módulo donde lo escribes. Un `use` de arriba del archivo no llega dentro de un `mod` hijo; dentro de cada módulo pones los `use` que necesite.

Hay una costumbre en Rust: para **funciones**, se trae el módulo padre (`use workshop::tools;` y luego `tools::hammer()`), así se ve de dónde viene. Para **tipos** (structs, enums, traits), se trae el tipo entero (`use std::collections::HashMap;`).

## `as`, grupos y `*`

Si dos cosas se llaman igual, puedes renombrar una con `as`:

```rust
use std::fmt::Result;
use std::io::Result as IoResult;

fn show() -> Result {
    Ok(())
}

fn read() -> IoResult<()> {
    Ok(())
}

fn main() {
    println!("{:?} {:?}", show(), read().is_ok());
}
```

Y para traer varias cosas del mismo sitio se agrupan con llaves; `self` dentro del grupo es el propio módulo:

```rust
use std::collections::{HashMap, HashSet};
use std::rc::{self, Rc};

fn main() {
    let mut seen = HashSet::new();
    seen.insert("roble");
    let mut stock = HashMap::new();
    stock.insert("roble", 3);

    let shared = Rc::new(5);
    let weak: rc::Weak<i32> = Rc::downgrade(&shared);
    println!("{seen:?} {stock:?} {:?}", weak.upgrade());
}
```

También existe `use std::collections::*;`, que trae **todo** lo público de un módulo. Úsalo poco: luego no se sabe de dónde salió cada nombre. Donde sí es habitual es en los tests, con `use super::*;`, que ya conoces.

## `pub use`: re-exportar

Un `use` normal es privado: el atajo solo vale dentro de tu módulo. Con `pub use` el atajo se vuelve **parte de tu módulo** y otros también pueden usarlo. Así puedes ordenar tu código por dentro en muchos módulos pero ofrecer por fuera rutas cortas:

```rust
mod kitchen {
    mod stove {
        pub fn boil(food: &str) -> String {
            format!("{food} hervido")
        }
    }

    mod oven {
        pub fn bake(food: &str) -> String {
            format!("{food} al horno")
        }
    }

    pub use oven::bake;
    pub use stove::boil;
}

fn main() {
    // `stove` y `oven` son privados, pero sus funciones se ofrecen desde `kitchen`.
    println!("{}", kitchen::boil("arroz"));
    println!("{}", kitchen::bake("pan"));
}
```

Quien use `kitchen` no necesita saber que por dentro hay una estufa y un horno. Si mañana mueves `boil` a otro módulo, cambias el `pub use` y nadie de fuera se entera. Las bibliotecas grandes hacen esto todo el rato: por eso dices `std::collections::HashMap` y no la ruta interna real donde está escrito.

## Un módulo por archivo

Hasta ahora escribíamos el contenido de cada módulo entre llaves. En un proyecto de Cargo, cuando un módulo crece, se lleva a **su propio archivo**. Se declara con `mod` y punto y coma, sin llaves, y Cargo busca el contenido en un archivo con ese nombre:

```text
src/
├── main.rs        mod workshop;          ← declara el módulo
├── workshop.rs    pub mod tools;          ← contenido de `workshop`
└── workshop/
    └── tools.rs   pub fn hammer() ...     ← contenido de `workshop::tools`
```

- En `src/main.rs` (o `src/lib.rs`), `mod workshop;` significa: «el contenido de `workshop` está en `src/workshop.rs`».
- En `src/workshop.rs`, `pub mod tools;` significa: «el contenido de `tools` está en `src/workshop/tools.rs`».

El archivo `src/workshop/tools.rs` contiene solo el cuerpo del módulo, sin `mod` alrededor:

```rust
pub fn hammer() -> &'static str {
    "martillo"
}
```

Las rutas no cambian nada: sigue siendo `workshop::tools::hammer()`, esté el módulo entre llaves o en su archivo. El árbol de módulos lo decides tú con `mod`; los archivos solo dicen dónde está escrito cada trozo.

Verás también una forma antigua: `src/workshop/mod.rs` en lugar de `src/workshop.rs`. Funciona igual, pero hoy se prefiere `workshop.rs`, para no tener veinte pestañas que se llaman `mod.rs`.

Un error común: crear `src/tools.rs` y olvidar escribir `mod tools;`. Un archivo que nadie declara con `mod` **no forma parte** del programa; el compilador ni lo mira.

## Misión

Una pregunta sobre archivos, unas líneas que ordenar y una cocina que se usa a través de sus re-exportaciones.
