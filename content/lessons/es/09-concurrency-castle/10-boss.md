---
title: "El Señor del Castillo"
summary: "Jefe final: un censo repartido entre threads y una armería que atiende pedidos con varios workers."
zone: 9
order: 10
xp: 200
boss: true
exercises: [boss-census, boss-armory]
---

En la torre más alta del Castillo de la Concurrencia, el Señor del Castillo vigila a cientos de soldados que trabajan a la vez sin pisarse. Para dejarte seguir hacia la Ciudadela Async, te pone dos pruebas: repartir trabajo entre threads sin perder ni un dato, y atender pedidos con varios workers sin vender dos veces la misma espada.

## Prueba 1: el gran censo

Los escribas han traído pergaminos de todas las aldeas. El Señor quiere saber qué palabras se repiten más, y lo quiere rápido.

- `word_frequencies(texts, workers)` reparte los textos en `workers` trozos seguidos (tamaño `len / workers` redondeado hacia arriba; 0 cuenta como 1). Cada trozo se procesa en un thread de un `thread::scope`, que cuenta sus palabras en **su propio** `HashMap`, sin candados. Al final, la función junta los mapas de todos los threads.
- Una palabra es un grupo seguido de letras (`char::is_alphabetic`), y se cuenta en minúsculas: `"¡Viva el Rey! viva"` tiene `viva` dos veces, `el` y `rey`.
- `top_words(frequencies, n)` da las `n` palabras más repetidas como `(palabra, veces)`, de más a menos veces; si empatan, en orden alfabético.

El consejo del Señor: que cada thread trabaje con lo suyo y se junte todo al final es más rápido que compartir un mapa con `Mutex`, porque nadie espera a nadie.

## Prueba 2: la armería

La armería recibe pedidos (`Order` con `id`, `item` y `quantity`) y tiene un stock de cada arma. `process(orders, stock, workers)` los atiende con varios workers:

- Los pedidos esperan en una cola compartida, `Arc<Mutex<VecDeque<Order>>>`. Cada worker (lanzado con `thread::spawn`; 0 workers cuenta como 1) saca un pedido, lo atiende y vuelve a por otro, hasta que la cola se vacía.
- Para atender un pedido, el worker bloquea el stock compartido (`Arc<Mutex<HashMap<String, u32>>>`): si el arma no existe, falla con `"unknown item: <item>"`; si no hay suficientes, con `"out of <item>"`; si hay, las resta.
- Cada worker envía el resultado de cada pedido por un canal. La función recoge todos los resultados y devuelve un `Report` con los `id` atendidos (`done`, ordenados) y los fallidos con su motivo (`failed`, ordenados por `id`), junto con el stock que queda.

Cuidado: comprobar el stock y restarlo tiene que pasar **con el mismo candado**. Si lo sueltas entre medias, dos workers podrían ver que queda una espada y venderla los dos.

Supera las dos pruebas para ganar la insignia del castillo.
