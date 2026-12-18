---
title: "La Maestra del Taller"
summary: "Jefe final: una biblioteca bien ordenada en módulos y el gestor de versiones del taller."
zone: 8
order: 10
xp: 200
boss: true
exercises: [boss-toolbox, boss-release]
---

En el fondo del Taller de Cargo, entre cajas de herramientas y etiquetas de versiones, trabaja la Maestra del Taller. Ella decide quién está listo para cruzar al Castillo de la Concurrencia, y solo deja pasar a quien sabe construir código que **otros** puedan usar: ordenado, con sus reglas protegidas y con versiones que no rompen a nadie.

## Prueba 1: la caja de herramientas

La Maestra guarda las piezas en cofres. Su biblioteca `toolbox` tiene dos módulos, y ofrece sus tipos con `pub use` para que se usen como `toolbox::Part` y `toolbox::Chest`.

- En `parts`, una `Part` tiene un nombre público y un peso **privado**. `Part::new(name, weight)` solo acepta pesos de 1 a 100; si no, da `Err("bad weight: <peso>")`. `weight()` lo lee.
- En `chests`, un `Chest` tiene un límite y sus piezas, ambos privados. `Chest::new(limit)` empieza vacío; `load()` da el peso total; `room()`, el sitio que queda; y `names()`, los nombres de sus piezas en orden. `add(part)` guarda la pieza si cabe, y si no cabe **la devuelve** dentro del `Err`, para que quien llamó no la pierda.
- `pack(parts, limit)` reparte las piezas en orden: cada una va al **primer** cofre donde quepa y, si no cabe en ninguno, a un cofre nuevo. Si una pieza pesa más que el límite, da `Err("too heavy: <nombre>")`.

El consejo de la Maestra: `pack` vive en `toolbox`, fuera de `chests`, así que no puede leer el límite de un cofre. Tiene que preguntarle con sus métodos públicos.

## Prueba 2: el gestor de versiones

Cada vez que el taller publica una versión, mira los cambios desde la anterior y sube el número según semver:

- `classify(commit)` lee mensajes como `"fix: tuerca floja"`, `"feat: nueva sierra"` o `"breaking: nuevo formato"` y da el tipo de cambio (`Fix`, `Feature` o `Breaking`) y el mensaje sin el prefijo. Con otro prefijo, `Err("unknown commit: <commit>")`.
- `bump(version, change)` sube la versión. A partir de la `1.0.0`: `Breaking` sube el mayor, `Feature` el menor y `Fix` el parche, poniendo a cero lo de la derecha. Antes de la `1.0.0`, todo baja un escalón: `Breaking` sube el menor, y `Feature` y `Fix` suben el parche.
- `release(version, commits)` elige el cambio **más grande** de todos, sube la versión y escribe el registro de cambios: la línea `## <versión nueva>` y después una línea `- [<fix|feat|breaking>] <mensaje>` por commit, en orden. Sin commits, `Err("nothing to release")`; con un commit desconocido, su error.

`Version` se muestra como `1.4.2` gracias a `Display`, y `Change` se ordena de menor a mayor (`Fix < Feature < Breaking`), así que `max()` te da el cambio más grande.

Supera las dos pruebas para ganar la insignia del taller.
