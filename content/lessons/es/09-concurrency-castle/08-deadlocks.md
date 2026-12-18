---
title: "Deadlocks"
summary: "Cuando dos threads se esperan para siempre, y las reglas para que no pase."
zone: 9
order: 8
xp: 80
exercises: [deadlock-quiz, deadlock-fill, vault-transfer]
---

Rust impide al compilar las *data races*: dos threads tocando el mismo dato sin orden. Pero hay un fallo de concurrencia que el compilador **no** puede impedir: el **deadlock** (bloqueo mutuo). El programa no falla ni hace panic; simplemente se queda parado para siempre. Hay que evitarlo con buenas costumbres, y esta lección te las da.

## Dos threads, dos candados

Imagina dos cámaras del tesoro, cada una con su `Mutex`. Un thread mueve oro de la A a la B: bloquea A y luego B. Otro lo mueve de la B a la A: bloquea B y luego A. Si los dos empiezan a la vez:

1. El thread 1 toma A.
2. El thread 2 toma B.
3. El thread 1 pide B... que tiene el thread 2. Espera.
4. El thread 2 pide A... que tiene el thread 1. Espera.

Ninguno suelta lo suyo porque está esperando lo del otro. Esperarán siempre. Este código puede quedarse colgado (por eso aquí solo se compila, no se ejecuta):

```rust no_run
use std::sync::Mutex;
use std::thread;

fn move_gold(from: &Mutex<u32>, to: &Mutex<u32>, amount: u32) {
    let mut a = from.lock().unwrap();
    let mut b = to.lock().unwrap(); // ← aquí se pueden esperar para siempre
    *a -= amount;
    *b += amount;
}

fn main() {
    let north = Mutex::new(1000);
    let south = Mutex::new(1000);
    thread::scope(|s| {
        s.spawn(|| for _ in 0..1000 { move_gold(&north, &south, 1) });
        s.spawn(|| for _ in 0..1000 { move_gold(&south, &north, 1) });
    });
    println!("{} {}", north.lock().unwrap(), south.lock().unwrap());
}
```

Lo peor de los deadlocks es que son **intermitentes**: depende de cómo reparta el sistema el tiempo entre los threads. Puede funcionar mil veces y quedarse colgado la mil una.

## Regla 1: siempre el mismo orden

La solución clásica: decidir un **orden fijo** para los candados y que todos los threads lo sigan. Si todos piden primero el candado de número menor, nunca puede haber un ciclo de esperas:

```rust
use std::sync::Mutex;
use std::thread;

fn move_gold(vaults: &[Mutex<u32>], from: usize, to: usize, amount: u32) {
    // Bloqueamos siempre primero el índice menor.
    let (first, second) = if from < to { (from, to) } else { (to, from) };
    let mut a = vaults[first].lock().unwrap();
    let mut b = vaults[second].lock().unwrap();
    let (src, dst) = if from < to { (&mut *a, &mut *b) } else { (&mut *b, &mut *a) };
    *src -= amount;
    *dst += amount;
}

fn main() {
    let vaults = [Mutex::new(1000), Mutex::new(1000)];
    thread::scope(|s| {
        s.spawn(|| for _ in 0..1000 { move_gold(&vaults, 0, 1, 1) });
        s.spawn(|| for _ in 0..1000 { move_gold(&vaults, 1, 0, 1) });
    });
    let total: u32 = vaults.iter().map(|v| *v.lock().unwrap()).sum();
    println!("oro total: {total}"); // siempre 2000
}
```

Ahora los dos threads compiten por el **mismo** primer candado. El que lo consigue toma también el segundo; el otro espera sin tener nada, así que no bloquea a nadie.

## Regla 2: nunca el mismo candado dos veces

Un thread que pide un candado que **ya tiene** se espera a sí mismo. Pasa sin querer cuando una función que tiene el candado llama a otra que también lo pide. Si necesitas volver a bloquear, suelta antes el guard con `drop`:

```rust
use std::sync::Mutex;

fn main() {
    let gold = Mutex::new(10);

    let guard = gold.lock().unwrap();
    let before = *guard;
    drop(guard); // sin esto, el siguiente lock() no volvería nunca

    *gold.lock().unwrap() += 5;
    println!("{before} → {}", gold.lock().unwrap());
}
```

¿Qué pasa con una transferencia de una cámara a **sí misma**? Con la regla 1, `from` y `to` serían el mismo candado pedido dos veces. Por eso hay que comprobar ese caso aparte, antes de bloquear nada.

## Regla 3: candados cortos y sin sorpresas

- Ten el guard el **menor tiempo** posible: calcula antes, bloquea solo para leer o escribir.
- No llames, con un candado cogido, a código que no controlas (una closure que te pasaron, un método de otro módulo): podría pedir otro candado y formar un ciclo.
- No esperes un mensaje de un canal con un candado cogido: quien tiene que enviarlo podría estar esperando ese candado.

## `try_lock`: intentar sin esperar

`try_lock()` intenta tomar el candado y, si está ocupado, devuelve un `Err` al momento en vez de esperar. Sirve para hacer otra cosa mientras tanto, o para rendirse y reintentar más tarde:

```rust
use std::sync::Mutex;

fn main() {
    let armory = Mutex::new(3);
    let guard = armory.lock().unwrap();
    match armory.try_lock() {
        Ok(_) => println!("dentro"),
        Err(_) => println!("ocupado: lo intento luego"),
    }
    drop(guard);
    println!("ahora sí: {}", armory.try_lock().is_ok());
}
```

## Misión

Una pregunta, un candado que hay que soltar a tiempo y las cámaras del tesoro del castillo, con transferencias que nunca se cuelgan.
