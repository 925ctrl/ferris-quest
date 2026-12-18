---
title: "Arquitectura: el núcleo y los bordes"
summary: "Separar la lógica del mundo exterior con traits: puertos, adaptadores, genéricos o dyn, y tests con dobles falsos."
zone: 12
order: 7
xp: 80
exercises: [ports-quiz, ports-fill, ports-signup]
---

Un programa pequeño puede mezclarlo todo en `main`. Uno que crece y vive años necesita **arquitectura**: una forma de organizarse para que cambiar una parte no rompa las demás. La idea más útil, y la que mejor encaja con Rust, es separar el **núcleo** (las reglas de tu programa) de los **bordes** (la base de datos, la red, el reloj, el disco).

## El problema

Mira esta función:

```rust no_run
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn daily_reward(player: &str) -> u32 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let last = fs::read_to_string(format!("{player}.last")).unwrap_or_default();
    let last: u64 = last.trim().parse().unwrap_or(0);
    if now - last >= 86_400 {
        fs::write(format!("{player}.last"), now.to_string()).unwrap();
        100
    } else {
        0
    }
}

fn main() {
    println!("{}", daily_reward("ferris"));
}
```

La regla es sencilla ("100 monedas si ha pasado un día"), pero está enredada con el reloj del sistema y con archivos. ¿Cómo pruebas que funciona con "ha pasado justo un día"? Tendrías que esperar un día o tocar archivos de verdad. Y si mañana los datos van a una base de datos, hay que reescribir la regla.

## Puertos: lo que el núcleo necesita, como traits

La solución es que el núcleo **declare lo que necesita** con traits, sin saber quién se lo da. Esos traits se llaman **puertos**:

```rust
use std::collections::HashMap;

/// What the core needs to know the time.
trait Clock {
    fn now(&self) -> u64;
}

/// What the core needs to remember claims.
trait ClaimStore {
    fn last_claim(&self, player: &str) -> Option<u64>;
    fn save_claim(&mut self, player: &str, at: u64);
}

const DAY: u64 = 86_400;

/// The rule, with no files and no system clock in sight.
fn daily_reward(player: &str, clock: &impl Clock, store: &mut impl ClaimStore) -> u32 {
    let now = clock.now();
    let ready = store.last_claim(player).is_none_or(|last| now - last >= DAY);
    if ready {
        store.save_claim(player, now);
        100
    } else {
        0
    }
}

// Adapters for the tests: a clock we control and a store in memory.
struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

impl ClaimStore for HashMap<String, u64> {
    fn last_claim(&self, player: &str) -> Option<u64> {
        self.get(player).copied()
    }

    fn save_claim(&mut self, player: &str, at: u64) {
        self.insert(player.to_string(), at);
    }
}

fn main() {
    let mut store = HashMap::new();
    assert_eq!(daily_reward("ferris", &FixedClock(1_000), &mut store), 100);
    assert_eq!(daily_reward("ferris", &FixedClock(1_000 + DAY - 1), &mut store), 0);
    assert_eq!(daily_reward("ferris", &FixedClock(1_000 + DAY), &mut store), 100);
    println!("la regla funciona en los tres casos");
}
```

Ahora la regla se prueba en microsegundos, con el tiempo que quieras. Las implementaciones de los puertos se llaman **adaptadores**: aquí, un reloj fijo y un `HashMap`; en producción, un reloj de verdad (`SystemTime`) y un adaptador que guarda en archivos o en una base de datos. El núcleo no cambia.

Esto tiene muchos nombres (arquitectura hexagonal, *ports and adapters*, *clean architecture*), pero la idea es una: **las dependencias apuntan hacia el núcleo**. El núcleo no importa nada del mundo exterior; el mundo exterior implementa los traits del núcleo.

## Genéricos o `dyn`

Hay dos formas de recibir un puerto, y ya conoces las dos de la Torre de los Traits:

- **Genéricos** (`impl Clock` o `<C: Clock>`): sin coste al ejecutar, el compilador genera una versión por tipo. Es lo habitual.
- **`dyn Trait`** (`&dyn Clock`, `Box<dyn Clock>`): una sola versión, con una pequeña indirección. Útil cuando eliges el adaptador al arrancar (por configuración) o guardas adaptadores distintos en una misma colección.

Un servicio que guarda sus puertos suele ser un struct genérico:

```rust
trait Notifier {
    fn notify(&mut self, message: &str);
}

struct Guild<N: Notifier> {
    members: Vec<String>,
    notifier: N,
}

impl<N: Notifier> Guild<N> {
    fn join(&mut self, name: &str) {
        self.members.push(name.to_string());
        self.notifier.notify(&format!("{name} se ha unido al gremio"));
    }
}

struct Recorder(Vec<String>);

impl Notifier for Recorder {
    fn notify(&mut self, message: &str) {
        self.0.push(message.to_string());
    }
}

fn main() {
    let mut guild = Guild { members: Vec::new(), notifier: Recorder(Vec::new()) };
    guild.join("Ferris");
    assert_eq!(guild.notifier.0, ["Ferris se ha unido al gremio"]);
    println!("{} miembro(s)", guild.members.len());
}
```

`Recorder` es un **doble de test**: un adaptador falso que apunta lo que recibe, para que el test compruebe qué se habría notificado sin enviar nada de verdad.

## Núcleo funcional, cáscara imperativa

Una forma aún más simple de la misma idea: haz que el núcleo sean **funciones puras**, que reciben datos y devuelven datos (o decisiones), y deja la entrada y salida en una capa fina por fuera. La función de recompensa podría ser `fn reward(now: u64, last: Option<u64>) -> u32`, sin traits, y `main` se encarga de leer el reloj y el archivo. Las funciones puras son las más fáciles de probar y de entender. Usa traits cuando el núcleo necesite **conversar** con el exterior a mitad de su trabajo.

## No exageres

Un trait con una sola implementación "por si acaso" es complejidad sin beneficio. Crea un puerto cuando haya una razón: **probar sin el mundo real** (reloj, red, disco, azar) o **cambiar de proveedor** de verdad. Un script de 100 líneas no necesita arquitectura hexagonal.

## Misión

Una pregunta sobre la dirección de las dependencias, unos huecos en un puerto de reloj y un servicio de registro de aventureros con sus dobles de test.
