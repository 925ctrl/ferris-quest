---
title: "El Granjero Gruñón"
summary: "Jefe final: un granero con struct, enum, match, Option y Result."
zone: 3
order: 10
xp: 170
boss: true
exercises: [boss-barn, boss-orders]
---

A la salida de la granja vive el Granjero Gruñón. No deja pasar a nadie hacia el Mercado de Colecciones sin antes poner a prueba su granero y sus pedidos. Sus dos pruebas usan todo lo de esta zona: structs, métodos, enums con datos, `match`, `Option` y `Result`.

## Prueba 1: el granero

El granero guarda tres productos, cada uno en un campo `u32`: `wheat` (trigo), `milk` (leche) y `eggs` (huevos). El enum `Product` dice de cuál se habla. Escribe los métodos de `Barn`:

- `Barn::new()` crea un granero vacío.
- `store(&mut self, product, amount)` añade esa cantidad del producto.
- `count(&self, product)` dice cuánto hay de ese producto.
- `take(&mut self, product, amount)` saca esa cantidad. Si no hay suficiente, no toca nada y devuelve `Err(BarnError::NotEnough)`; si la hay, devuelve `Ok` con lo que queda.

Pista del granjero: un método privado que devuelva `&mut u32` del campo correcto según el `Product` te ahorra repetir el `match` en cada método.

## Prueba 2: los pedidos

Los pedidos llegan como texto: `"trigo 5"`, `"leche 2"`, `"huevos 12"`. Escribe `parse_order(text)`, que devuelve `Some(Order)` si el texto es válido y `None` si no lo es:

- La primera palabra es el producto: `trigo`, `leche` o `huevos`.
- La segunda es la cantidad, un número mayor que 0.
- Cualquier otra cosa (producto desconocido, cantidad que no es número, 0, falta una parte) da `None`.

`text.split_once(' ')` parte un texto en el primer espacio y devuelve `Option<(&str, &str)>`: perfecto para un `let else`.

Supera las dos pruebas para conseguir la insignia de la granja.
