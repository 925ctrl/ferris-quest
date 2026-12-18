---
title: "La Guardiana de la Cumbre"
summary: "Jefe final del curso: una caché LRU rápida y un libro de cuentas que nunca queda a medias."
zone: 12
order: 10
xp: 300
boss: true
exercises: [boss-lru, boss-ledger]
---

En la cima de la montaña, por encima de las nubes, te espera la última guardiana. No lanza hechizos ni levanta muros: hace preguntas. ¿Tu código es rápido porque lo mediste o porque lo esperas? ¿Tus tipos impiden los errores o solo los documentan? ¿Puede fallar a medias? Para coronar la cumbre, te pone dos pruebas que reúnen todo lo que has aprendido.

## Prueba 1: la memoria de la guardiana

La guardiana recuerda a los últimos visitantes, pero su memoria tiene un límite: cuando se llena, olvida al que vio hace más tiempo. Es una **caché LRU** (*least recently used*), una de las estructuras más usadas en servidores, bases de datos y navegadores.

- `LruCache::new(capacidad)` crea una caché vacía (la capacidad es al menos 1).
- `put(clave, valor)` guarda la entrada. Si la clave ya estaba, actualiza su valor. Si es nueva y la caché está llena, primero **expulsa** la entrada que lleva más tiempo sin usarse y la devuelve como `Some((clave, valor))`.
- `get(&clave)` da el valor, y **cuenta como uso**: esa entrada pasa a ser la más reciente. Por eso necesita `&mut self`.
- Actualizar una clave con `put` también cuenta como uso.

La parte difícil es la velocidad. Lo obvio, buscar la entrada más antigua recorriendo todas, funciona con diez entradas y se arrastra con diez mil. La guardiana probará tu caché con capacidad 10 000 y 200 000 operaciones.

El consejo de la guardiana: un contador que sube con cada uso da a cada entrada su "momento". Un `HashMap` encuentra el valor de una clave al instante, y un `BTreeMap` ordenado por momento sabe siempre cuál es el más antiguo: su primera entrada, que `pop_first` saca. Mantén los dos de acuerdo en cada operación.

## Prueba 2: el libro de cuentas

Los habitantes de la montaña guardan sus monedas en el libro de cuentas de la guardiana. Y la guardiana tiene una regla sagrada: **una operación se hace entera o no se hace**. Una transferencia que falla a mitad, con el dinero ya sacado de una cuenta y sin llegar a la otra, es imperdonable.

- Los tipos ya están diseñados con lo que viste en la cumbre: `Cents` y `AccountId` son newtypes (nadie confundirá un número de cuenta con una cantidad), cada operación es una variante de `Command` y cada fallo, una de `LedgerError`.
- `execute(comando)` valida y aplica el comando y lo apunta en el historial. Si algo falla, devuelve el error y el libro queda **exactamente** como estaba: ni saldos ni historial cambian.
- Las reglas: abrir una cuenta que ya existe es `AlreadyExists`; usar una que no existe, `UnknownAccount`; mover 0 monedas, `ZeroAmount`; sacar más de lo que hay, `Insufficient` (con el saldo y lo que hacía falta, para que el mensaje pueda ser útil); transferir a la misma cuenta, `SameAccount`; cerrar una cuenta con dinero, `NotEmpty`.
- `replay(comandos)` reconstruye un libro desde cero aplicando una lista de comandos. Con el historial de un libro, debe dar otro idéntico. Si un comando falla, da su posición y el error.

Esa última pieza es una idea de arquitectura muy usada (*event sourcing*): si el historial es la fuente de la verdad, puedes reconstruir el estado cuando quieras, auditar cada cambio o reproducir un error paso a paso.

El consejo de la guardiana: valida **todo** antes de escribir **nada**. Si cada comando primero comprueba y solo al final modifica, la regla sagrada se cumple sola.

Supera las dos pruebas para ganar la última insignia y coronar la Cumbre Senior. Desde aquí arriba se ve todo el camino que has recorrido, desde aquel primer `println!` en la Aldea Inicial. Enhorabuena: ya hablas Rust.
