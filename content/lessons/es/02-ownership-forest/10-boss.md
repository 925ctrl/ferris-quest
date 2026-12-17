---
title: "El Ent del Bosque"
summary: "Jefe final: una mochila que crece por referencia y la última palabra de una frase."
zone: 2
order: 10
xp: 160
boss: true
exercises: [boss-inventory, boss-last-word]
---

En el corazón del bosque, un Ent anciano guarda el camino hacia la Granja de Structs. Habla despacio y solo deja pasar a quien entiende quién es dueño de qué. Sus dos pruebas usan todo lo de esta zona: `String`, `&str`, `&mut` y slices.

## Prueba 1: la mochila

Tu mochila es un `String` con los objetos separados por coma y espacio: `"espada, escudo"`. Escribe dos funciones:

- `add_item(bag, item)` recibe la mochila como `&mut String` y añade el objeto. Si la mochila está vacía, el objeto va solo; si no, va detrás de `", "`.
- `count_items(bag)` recibe la mochila prestada como `&str` y devuelve cuántos objetos tiene. Una mochila vacía tiene 0.

Pistas del Ent: `is_empty()` te dice si un texto está vacío, y en una mochila con objetos hay siempre una coma menos que objetos.

## Prueba 2: la última palabra

Escribe `last_word(text)`, que devuelve la última palabra de una frase como slice del propio texto, sin copiar nada. Si no hay espacios, la frase entera es una sola palabra.

Es como la primera palabra, pero al revés: recorre el texto con `char_indices()` y recuerda dónde empieza la palabra que viene después de cada espacio. Un espacio ocupa 1 byte, así que la palabra siguiente empieza en `i + 1`.

Supera las dos pruebas para conseguir la insignia del bosque.
