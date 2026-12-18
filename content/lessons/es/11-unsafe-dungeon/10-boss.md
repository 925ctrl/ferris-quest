---
title: "El Guardián de la Mazmorra"
summary: "Jefe final: una macro que genera comandos y un Vec construido a mano sobre memoria cruda."
zone: 11
order: 10
xp: 200
boss: true
exercises: [boss-commands, boss-minivec]
---

En lo más hondo de la Mazmorra Unsafe, donde el compilador ya no puede ver, te espera el Guardián. No vigila tesoros: vigila las dos herramientas más poderosas de Rust, las que escriben código y las que trabajan sin red. Para dejarte salir hacia la Cumbre, te pide que demuestres que sabes usar las dos.

## Prueba 1: el grimorio de comandos

Los juegos de texto de la mazmorra entienden órdenes como `lumen` o `aperio`. Cada vez que alguien añade un comando, hay que tocar tres sitios: el enum, la función que da su palabra y la que lo reconoce. El Guardián quiere que **una macro** lo genere todo a partir de una sola lista.

```text
commands! {
    enum Spell {
        Light = "lumen",
        Open = "aperio",
    }
}
```

- La macro recibe `enum Nombre { Variante = "palabra", ... }`, con al menos una variante y coma final opcional. El enum (con `Debug`, `Clone`, `Copy`, `PartialEq` y `Eq`) ya lo genera.
- Tú añades al `impl` tres cosas: `ALL`, una constante con todas las variantes en el orden en que se escribieron; `word(self)`, que da la palabra de cada una; y `parse(text)`, que encuentra la variante por su palabra.
- `parse` es tolerante: no distingue mayúsculas de minúsculas e ignora los espacios de los lados, así que `"  LuMeN "` es `Light`. Si no hay ninguna, `None`.

El consejo del Guardián: cada una de las tres piezas es una repetición distinta sobre las mismas variables `$variant` y `$word`. `str::eq_ignore_ascii_case` compara dos textos sin mirar mayúsculas.

## Prueba 2: el cofre sin fondo

Todo `Vec` que has usado es, por dentro, un puntero, una capacidad y una longitud, y un poco de `unsafe` muy cuidadoso. El Guardián te pide que construyas el tuyo, `MiniVec<T>`, sobre memoria cruda.

Para pedir memoria sin `Vec` se usa `std::alloc`, y eso ya está escrito en `grow`:

- `Layout::array::<T>(n)` describe la memoria para `n` valores de tipo `T` (tamaño y alineación).
- `alloc::alloc(layout)` reserva esa memoria **sin inicializar**; `alloc::realloc` la agranda moviendo lo que hubiera; `alloc::dealloc(ptr, layout)` la devuelve, con el **mismo** layout con el que se pidió.
- `NonNull<T>` es un `*mut T` que nunca es nulo. `NonNull::dangling()` es un puntero bien alineado que no apunta a nada, para cuando todavía no hay memoria.

Lo que te toca:

- `push` crece si `len == cap` y escribe el valor justo detrás del último. Para escribir en memoria sin inicializar usa `ptr.write(valor)`: una asignación normal (`*ptr = valor`) intentaría soltar "lo que había", que es basura.
- `pop` saca el último valor y te da su propiedad, con `ptr.read()`. Después de leerlo, ese hueco ya no cuenta como inicializado.
- `get(i)` da `None` fuera de rango, y `as_slice` da los `len` primeros valores como un `&[T]`.
- El `Drop` tiene que soltar cada valor que quede **y luego** devolver la memoria. Si te olvidas de lo primero, los `String` que guardes se quedan sin liberar; si sueltas un valor que ya sacaste con `pop`, es un *double free*, y eso es UB.

Recuerda el invariante en cada línea: los primeros `len` huecos están inicializados, y ninguno más. Cada `unsafe` de tu código debería poder justificarse con él en su `// SAFETY:`.

Supera las dos pruebas para ganar la insignia de la mazmorra.
