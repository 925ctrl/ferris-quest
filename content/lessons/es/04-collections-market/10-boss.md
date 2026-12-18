---
title: "La Mercadera Implacable"
summary: "Jefe final: un mercado con HashMap, Vec, texto e iteradores."
zone: 4
order: 10
xp: 180
boss: true
exercises: [boss-market, boss-report]
---

En el puesto más grande del mercado manda la Mercadera Implacable. Nadie cruza hacia el Pantano de Errores sin antes llevarle las cuentas: un inventario que no pierda ni una pera y un informe del día sin un solo error. Sus dos pruebas usan todo lo de esta zona: `Vec`, `String`, `HashMap`, la API `entry` e iteradores.

## Prueba 1: el inventario

El mercado guarda sus existencias en un `HashMap<String, u32>`: producto → unidades. Escribe los métodos de `Market`:

- `Market::new()` crea un mercado sin existencias.
- `restock(&mut self, item, amount)` añade unidades del producto, exista o no.
- `stock(&self, item)` dice cuántas unidades hay; 0 si el producto nunca existió.
- `sell(&mut self, item, amount)` vende y devuelve `Ok` con lo que queda. Si el producto nunca existió, `Err(SellError::Unknown)`; si no hay suficientes, `Err(SellError::NotEnough(las que hay))` sin tocar nada.
- `sold_out(&self)` devuelve los productos con 0 unidades, en orden alfabético.

Pista de la mercadera: `get_mut(&clave)` es como `get`, pero devuelve `Option<&mut V>`, así puedes cambiar el valor sin buscarlo dos veces.

## Prueba 2: el informe del día

Las ventas se apuntan en un registro de texto, una por línea: `"Uva 3"`, `"pan 2"`. Escribe `daily_report(log)`, que devuelve un `Vec<(String, u32)>` con el total de unidades de cada producto:

- El nombre no distingue mayúsculas ni espacios: `"Uva 3"` y `"  uva   4"` son el mismo producto, `"uva"`.
- Una línea válida tiene **exactamente** dos palabras, y la segunda es un número. Las demás se ignoran.
- El informe va ordenado alfabéticamente por producto. Recuerda que el orden de un `HashMap` no está garantizado.

Y escribe `best_seller(report)`, que devuelve el nombre del producto con más unidades. Si hay empate, gana el primero del informe, que es el primero en orden alfabético. Un informe vacío da `None`.

Supera las dos pruebas para conseguir la insignia del mercado.
