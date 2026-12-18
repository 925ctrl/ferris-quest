---
title: "El Barquero del Río"
summary: "Jefe final: reglas hechas de closures guardadas en cajas y un ferri que es un iterador con un registro compartido."
zone: 7
order: 10
xp: 200
boss: true
exercises: [boss-rules, boss-ferry]
---

En el último recodo del Río Funcional, el Barquero espera junto a su ferri. Solo lleva al Taller de Cargo a quien demuestre dominar la corriente: funciones que se guardan como datos, iteradores hechos a mano y datos compartidos que cambian sin romper ninguna regla.

## Prueba 1: las reglas de carga

El Barquero decide qué cargas suben al ferri con una lista de reglas con nombre. Cada regla es una closure que recibe el peso y dice si se cumple. Como cada closure tiene su propio tipo, se guardan en cajas: `Box<dyn Fn(u32) -> bool>`.

Escribe:

- `Rules::new()`, sin reglas.
- `add(name, rule)`, que guarda la regla con su nombre. El parámetro es `rule: impl Fn(u32) -> bool + 'static`: el `'static` pide que la closure sea dueña de todo lo que captura (escríbelas con `move`), porque se guarda para usarla más tarde.
- `broken(weight)`, los nombres de las reglas que **no** se cumplen, en el orden en que se añadieron.
- `passes(weight)`, si se cumplen todas.
- `at_most(limit)` y `at_least(limit)`, que **devuelven** closures listas para usar como reglas.
- `load(rules, cargo)`, que reparte las cargas en `(aceptadas, rechazadas)`, en orden.

Pista del Barquero: con `Box::new(rule)` conviertes la closure en la caja que guarda el `Vec`.

## Prueba 2: el ferri incansable

El ferri va de parada en parada y, al llegar al final, da la vuelta: con las paradas `["Molino", "Puente", "Lago"]` visita `Molino, Puente, Lago, Puente, Molino, Puente...` sin parar nunca. Implementa `Iterator` para `Ferry`:

- Cada `next()` da el nombre de la parada actual y avanza a la siguiente, dando la vuelta en los extremos.
- Con una sola parada, el ferri se queda siempre en ella. Sin paradas, `next()` da `None`.
- Cada llegada se apunta en un registro compartido, `Rc<RefCell<Vec<String>>>`, que pueden usar varios ferris a la vez.

Escribe `Ferry::new(stops, log)`, que empieza en la primera parada y guarda otro dueño del registro, y `visits(log, stop)`, que cuenta cuántas veces aparece una parada en el registro.

Supera las dos pruebas para conseguir la insignia del río.
