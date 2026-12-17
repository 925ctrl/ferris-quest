---
title: "Tipos de datos"
summary: "Enteros, decimales, booleanos, caracteres, tuplas y arrays."
zone: 1
order: 6
xp: 50
exercises: [types-float-quiz, types-overflow-quiz, types-fill-annot, types-average]
---

Cada valor en Rust tiene un **tipo**: le dice al compilador qué clase de dato es y qué se puede hacer con él. Casi siempre Rust lo **deduce** solo, pero también puedes escribirlo tú con `:`.

```rust
fn main() {
    let level = 3; // Rust deduce i32
    let gold: u32 = 120; // tipo escrito a mano
    println!("Nivel {level}, oro {gold}");
}
```

Lo que va detrás de `//` es un **comentario**: Rust lo ignora. Sirve para dejar notas a quien lea el código.

## Números enteros

| Tipo | Valores |
| --- | --- |
| `i32` | Enteros con signo, de unos −2 100 millones a +2 100 millones. Es el tipo por defecto. |
| `u32` | Enteros sin signo (`u` de *unsigned*): de 0 a unos 4 200 millones. |
| `i64`, `u64` | Como los anteriores pero mucho más grandes. |
| `u8` | De 0 a 255. Ideal para un byte. |
| `usize` | El tamaño de las posiciones en memoria. Se usa para índices y longitudes. |

Un tipo sin signo no puede guardar números negativos. Si lo intentas, el compilador se niega a compilar:

```rust compile_fail=E0600
fn main() {
    let small: u8 = -1;
    println!("{small}");
}
```

## Números decimales

Los decimales usan `f64` (el tipo por defecto) o `f32`. Se escriben con punto: `3.5`.

```rust
fn main() {
    let speed = 2.5; // f64
    let time = 4.0;
    println!("Distancia: {}", speed * time);
}
```

Fíjate: `{}` vacío también funciona. Rust pone ahí el valor que va después de la coma.

Rust **no mezcla** enteros y decimales sin que se lo pidas. Para convertir un entero en `f64` se usa `as`:

```rust
fn main() {
    let coins: i32 = 7;
    let half = coins as f64 / 2.0;
    println!("{half}");
}
```

Y al dividir dos enteros, el resultado es entero: `7 / 2` da `3`, no `3.5`.

## Booleanos y caracteres

- `bool` vale `true` (verdadero) o `false` (falso).
- `char` es un solo carácter entre comillas simples: `'a'`, `'ñ'`, `'🦀'`.

```rust
fn main() {
    let has_key: bool = true;
    let symbol: char = '🦀';
    println!("¿Llave? {has_key}. Símbolo: {symbol}");
}
```

## Tuplas y arrays

Una **tupla** agrupa valores de tipos distintos. Se accede con `.0`, `.1`…

```rust
fn main() {
    let position: (i32, i32) = (3, -2);
    println!("x = {}, y = {}", position.0, position.1);
}
```

Un **array** guarda varios valores del mismo tipo y su longitud es fija. Se accede con `[índice]`, empezando en 0:

```rust
fn main() {
    let scores = [10, 20, 30];
    println!("Primero: {}, total de elementos: {}", scores[0], scores.len());
}
```

## Misión

Cuatro retos. El último es una función de verdad que trabaja con decimales.
