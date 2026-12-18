---
title: "Lifetimes"
summary: "Anotar cuánto viven las referencias con 'a."
zone: 6
order: 8
xp: 80
exercises: [life-quiz, life-fill, life-words]
---

En el Bosque del Ownership viste que Rust no deja que una referencia viva más que el dato al que apunta: nada de referencias colgantes. Casi siempre el compilador lo comprueba solo. Pero hay casos en que necesita que le **digas** cómo se relacionan las referencias. Para eso están los **lifetimes**.

## El problema

Una función que devuelve el texto más largo de dos:

```rust compile_fail=E0106
fn longest(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    println!("{}", longest("pantano", "río"));
}
```

El compilador dice que le falta un *lifetime specifier*. Piensa como él: la función devuelve una referencia, pero ¿prestada de `x` o de `y`? Depende de los datos, así que no puede saber cuánto tiempo será válida. Y sin saberlo, no puede comprobar que nadie la use cuando ya no exista.

## Anotar con `'a`

Un lifetime es un nombre para "el tiempo que vive una referencia". Se escribe con un apóstrofo, normalmente `'a`, y se declara entre `<>` como un genérico:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let a = String::from("pantano");
    let b = String::from("río");
    println!("{}", longest(&a, &b)); // pantano
}
```

Se lee: "hay un tiempo `'a`; `x` e `y` viven al menos `'a`, y lo que devuelvo también vive `'a`". En la práctica, `'a` acaba siendo el **más corto** de los dos: el resultado es válido mientras lo sean los dos textos.

Importante: las anotaciones **no cambian** cuánto vive nada. Solo describen la relación para que el compilador pueda comprobarla.

## El compilador lo comprueba

Con esa información, Rust detecta este error:

```rust compile_fail=E0597
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let a = String::from("pantano");
    let result;
    {
        let b = String::from("río");
        result = longest(&a, &b);
    }
    println!("{result}");
}
```

`b` desaparece al cerrar las llaves, pero `result` se usa después. Aquí `result` sería `"pantano"`, que sigue vivo, pero el compilador no lo sabe: por la firma, el resultado podría venir de `b`. Así que dice que `b` no vive lo suficiente. Mejor un aviso de más que una referencia colgante.

## Solo lo que hace falta

Si el resultado solo depende de uno de los parámetros, solo ese lleva `'a`:

```rust
fn first_or_default<'a>(list: &[&'a str], default: &'a str) -> &'a str {
    list.first().copied().unwrap_or(default)
}

fn announce<'a>(text: &'a str, speaker: &str) -> &'a str {
    println!("{speaker} anuncia algo");
    text
}

fn main() {
    let names = ["Ferris", "Corro"];
    println!("{}", first_or_default(&names, "nadie"));
    let speaker = String::from("la bruja");
    println!("{}", announce("¡Al agua!", &speaker));
}
```

En `announce`, `speaker` no lleva `'a`: el resultado nunca sale de él, así que puede vivir menos. En `first_or_default`, el `'a` va en los `&str` de dentro del slice, no en el slice: el texto devuelto viene de dentro de la lista.

## ¿Y por qué antes no hacía falta?

En el Bosque escribiste `fn first_word(s: &str) -> &str` sin ningún `'a`. Funcionaba porque solo había **una** referencia de entrada: si se devuelve una referencia, tiene que venir de ahí. En esos casos claros Rust pone los lifetimes por ti. Lo verás con detalle en la próxima lección.

## Misión

Una pregunta, un hueco y tres funciones que devuelven textos prestados.
