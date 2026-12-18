---
title: "El Guardián de la Torre"
summary: "Jefe final: una bolsa genérica con trait bounds y un consejo de guardianes con dyn y lifetimes."
zone: 6
order: 10
xp: 200
boss: true
exercises: [boss-bag, boss-riddles]
---

En lo alto de la Torre de los Traits espera el Guardián, un autómata de bronce que habla en acertijos. Para bajar hacia el Río Funcional hay que superar sus dos pruebas: una bolsa que acepte cualquier objeto sin saber de qué tipo es, y un consejo de guardianes que juzgan respuestas cada uno a su manera.

## Prueba 1: la bolsa sin fondo (que sí tiene fondo)

Los objetos de la torre implementan el trait `Item`, con `name()`, `weight()` y `value()`. Ya tienes dos: `Sword` (pesa 5, vale `damage * 10`) y `Gem` (pesa 1, vale `carats * 50`). Escribe `Bag<T>`, una bolsa genérica que solo admite tipos que implementen `Item`:

- `Bag::new(max_weight)` crea una bolsa vacía con un peso máximo.
- `add(item)` mete el objeto y devuelve `Ok(())`; si con él se pasaría del peso máximo, no lo mete y lo **devuelve** en `Err(item)`, para que no se pierda.
- `total_weight()` y `total_value()` suman los pesos y los valores.
- `most_valuable()` da `Some(&objeto)` con más valor (el primero si hay empate) o `None`.
- `find(name)` da `Some(&objeto)` con ese nombre, o `None`.
- `names()` da los nombres en orden alfabético.

Pista del guardián: pon el bound en el `impl`, `impl<T: Item> Bag<T>`, y guarda los objetos en un `Vec<T>`.

## Prueba 2: el consejo de los acertijos

Un acertijo se escribe en una línea: `"¿Qué tiene dientes y no muerde? Un peine"`. La pregunta va hasta el `?` y la respuesta es lo que sigue. Escribe `parse_riddle(line)`, que devuelve un `Riddle<'a>` con `question` y `answer` como trozos prestados de la línea, sin espacios alrededor (y sin el `?`). Si no hay `?`, o la pregunta o la respuesta quedan vacías, `None`.

Después, tres guardianes juzgan respuestas con el trait `Guardian`:

- `accepts(riddle, reply)` es un método **por defecto**: acepta si `reply`, sin espacios alrededor, es igual a la respuesta sin importar mayúsculas.
- `Sphinx` se llama `"Sphinx"` y usa el método por defecto.
- `Owl` se llama `"Owl"` y es estricto: solo acepta la respuesta exacta, letra por letra (sin quitar espacios).
- `Troll` se llama `"Troll"` y es generoso: acepta si la respuesta aparece en cualquier parte de `reply`, sin importar mayúsculas.

Por último, `convinced(council, riddle, reply)` recibe un consejo de guardianes mezclados (`&[Box<dyn Guardian>]`) y devuelve los nombres de los que aceptan la respuesta, en orden.

Supera las dos pruebas para conseguir la insignia de la torre.
