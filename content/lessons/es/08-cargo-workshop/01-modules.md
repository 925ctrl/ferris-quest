---
title: "Módulos"
summary: "Ordenar el código en módulos con mod, y llegar a cada cosa por su ruta."
zone: 8
order: 1
xp: 60
exercises: [mod-quiz, mod-fill, mod-garden]
---

Bienvenido al Taller de Cargo. Hasta ahora todo tu código vivía en un solo archivo, sin más orden que el de arriba abajo. En los proyectos de verdad hay cientos de funciones, structs y traits, y hace falta guardarlos en cajones con nombre. Esos cajones son los **módulos**.

## `mod`: un cajón con nombre

Un módulo se declara con `mod` y un nombre, y dentro se ponen funciones, structs, enums, traits... o más módulos:

```rust
mod workshop {
    pub fn welcome() -> String {
        String::from("¡Bienvenido al taller!")
    }
}

fn main() {
    println!("{}", workshop::welcome());
}
```

Dos cosas nuevas:

- Para usar `welcome` desde fuera del módulo escribimos su **ruta**: `workshop::welcome`. Las partes de una ruta se separan con `::`, igual que en `String::from` o `Vec::new`.
- La función lleva `pub`. Todo lo que hay dentro de un módulo es **privado** por defecto: sin `pub`, `main` no podría verla. La siguiente lección trata a fondo la visibilidad.

## Módulos dentro de módulos

Los módulos se anidan y forman un árbol. La raíz de ese árbol es el propio crate, y se llama `crate`:

```rust
mod workshop {
    pub mod tools {
        pub fn hammer() -> &'static str {
            "martillo"
        }
    }

    pub mod wood {
        pub fn plank() -> &'static str {
            "tablón"
        }
    }
}

fn main() {
    // Ruta absoluta: empieza en la raíz, `crate`.
    println!("{}", crate::workshop::tools::hammer());
    // Ruta relativa: empieza donde estamos (aquí, la raíz).
    println!("{}", workshop::wood::plank());
}
```

El árbol de este programa es:

```text
crate
└── workshop
    ├── tools
    │   └── hammer
    └── wood
        └── plank
```

Para llegar a `hammer` hay que recorrer el camino `workshop` → `tools` → `hammer`, y **cada módulo del camino** tiene que ser visible: por eso `tools` y `wood` también llevan `pub`.

## `self` y `super`

Dentro de un módulo, las rutas relativas empiezan en ese módulo. Dos palabras ayudan a moverse por el árbol:

- `self` es el módulo actual.
- `super` es el módulo padre, como `..` en las carpetas.

```rust
mod workshop {
    fn sharpen(tool: &str) -> String {
        format!("{tool} afilado")
    }

    pub mod tools {
        pub fn saw() -> String {
            // `sharpen` está en el padre, `workshop`.
            super::sharpen("serrucho")
        }

        pub fn chisel() -> String {
            self::polish(super::sharpen("formón"))
        }

        fn polish(tool: String) -> String {
            format!("{tool} y pulido")
        }
    }
}

fn main() {
    println!("{}", workshop::tools::saw());
    println!("{}", workshop::tools::chisel());
}
```

Fíjate en que `tools::saw` puede llamar a `sharpen` aunque `sharpen` no sea `pub`: un módulo hijo **sí ve** lo privado de sus antepasados. Lo privado solo se esconde hacia fuera, nunca hacia dentro.

## Structs, enums y `impl` en módulos

En un módulo cabe cualquier cosa, y los tipos se nombran por su ruta igual que las funciones:

```rust
mod shop {
    #[derive(Debug)]
    pub enum Wood {
        Pine,
        Oak,
    }

    pub fn price(wood: &Wood) -> u32 {
        match wood {
            Wood::Pine => 5,
            Wood::Oak => 12,
        }
    }
}

fn main() {
    let order = vec![shop::Wood::Oak, shop::Wood::Pine];
    let total: u32 = order.iter().map(shop::price).sum();
    println!("{order:?} cuesta {total}"); // [Oak, Pine] cuesta 17
}
```

Dentro de `shop` decimos `Wood::Pine`; desde fuera, `shop::Wood::Pine`.

## ¿Para qué sirven?

- **Ordenar**: cada idea en su cajón (`tools`, `wood`, `prices`...), y el árbol de módulos cuenta cómo está hecho el programa.
- **Evitar choques de nombres**: `tools::new` y `wood::new` pueden convivir.
- **Esconder detalles**: lo que no es `pub` solo se usa por dentro, y puedes cambiarlo sin romper a nadie.

## Misión

Una pregunta, una ruta por completar y el jardín del taller ordenado en módulos.
