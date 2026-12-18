---
title: "La Bruja del Pantano"
summary: "Jefe final: un lector de configuración con errores propios y una travesía que puede fallar."
zone: 5
order: 10
xp: 180
boss: true
exercises: [boss-expedition, boss-crossing]
---

En el corazón del pantano, sobre una cabaña con patas de rana, vive la Bruja del Pantano. Nadie llega a la Torre de los Traits sin cruzar sus aguas, y ella solo deja pasar a quien sabe fallar con elegancia: sin panics, sin errores tragados en silencio y con mensajes que se puedan leer.

## Prueba 1: el pergamino de la expedición

La expedición se describe en un texto con una línea por dato, `clave = valor`:

```text
# expedición al centro del pantano
guide = Ferris
boats = 2
lanterns = 5
```

Escribe `parse_expedition(text)`, que devuelve un `Expedition` o un `ConfigError`:

- Las líneas vacías y las que empiezan por `#` se ignoran.
- Una línea sin `=` da `ConfigError::BadLine(n)`, donde `n` es el número de línea contando desde 1 (las líneas ignoradas también cuentan).
- Claves y valores van sin espacios alrededor. Las claves válidas son `guide`, `boats` y `lanterns`; cualquier otra da `ConfigError::UnknownKey(clave)`.
- `boats` y `lanterns` son números: si no se pueden leer, el `ParseIntError` se convierte en `ConfigError::BadNumber` con `From` y `?`.
- Si al final falta alguna de las tres claves, `ConfigError::Missing(clave)`, comprobando en el orden `guide`, `boats`, `lanterns`.

Además, implementa `Display` para `ConfigError`:

- `BadLine(3)` → `line 3: expected key = value`
- `UnknownKey("cat")` → `unknown key: cat`
- `BadNumber(e)` → `bad number: ` seguido del mensaje de `e`
- `Missing("boats")` → `missing key: boats`

Pista de la bruja: guarda cada valor en una variable `Option` mientras lees, y al final conviértelas con `ok_or(...)?`.

## Prueba 2: la travesía

Una ruta es una lista de pasos separados por comas: `"mud, rock, rest 4, water"`. Cada paso gasta energía: `rock` 1, `mud` 3 y `water` 5. El paso `rest N` **recupera** `N` de energía. Escribe `cross(route, energy)`, que devuelve la energía que queda al final, con `Box<dyn Error>` como error:

- Los pasos van sin espacios alrededor, y los pasos vacíos se ignoran.
- Un terreno desconocido da el error de texto `unknown terrain: <paso>`.
- Si `N` en `rest N` no es un número, el error de `parse`, pasado con `?`.
- Si un paso cuesta más energía de la que queda, un error `Exhausted { step, needed, left }`, donde `step` es la posición del paso contando desde 1 entre los pasos no vacíos. Se imprime `exhausted at step <step>: needed <needed>, had <left>`.

Y escribe `best_route(routes, energy)`: de varias rutas, devuelve `Some((posición, energía que queda))` de la que deja más energía, ignorando las que fallan. Si hay empate gana la primera; si todas fallan, `None`.

Supera las dos pruebas para conseguir la insignia del pantano.
