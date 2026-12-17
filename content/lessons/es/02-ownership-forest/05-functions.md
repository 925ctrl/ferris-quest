---
title: "Ownership y funciones"
summary: "Pasar un valor a una función lo mueve; devolverlo lo devuelve."
zone: 2
order: 5
xp: 60
exercises: [fn-move-quiz, fn-order-return, fn-give-back]
---

Pasar un valor a una función funciona igual que asignarlo: los tipos Copy se copian y los demás **se mueven**.

## Pasar un valor lo mueve

```rust compile_fail=E0382
fn equip(item: String) {
    println!("Te equipas: {item}");
} // aquí item sale de su scope y el String se libera

fn main() {
    let shield = String::from("Escudo de roble");
    equip(shield);
    println!("{shield}");
}
```

Al llamar a `equip(shield)`, el `String` pasa a ser del parámetro `item`. Cuando `equip` termina, `item` sale de su scope y el texto se libera. Por eso `shield` ya no se puede usar después.

Con un número no pasa:

```rust
fn heal(hp: i32) -> i32 {
    hp + 20
}

fn main() {
    let hp = 50;
    let new_hp = heal(hp);
    println!("Antes {hp}, ahora {new_hp}");
}
```

## Devolver un valor también lo mueve

Una función puede **dar** la propiedad de un valor devolviéndolo:

```rust
fn forge() -> String {
    let blade = String::from("Hoja recién forjada");
    blade // se mueve hacia quien llamó a la función
}

fn main() {
    let item = forge();
    println!("Tienes: {item}");
}
```

Así que, para usar un valor dentro de una función y seguir teniéndolo después, podrías pasarlo y que la función te lo devolviera:

```rust
fn engrave(mut item: String) -> String {
    item.push_str(" (grabado)");
    item
}

fn main() {
    let ring = String::from("Anillo");
    let ring = engrave(ring);
    println!("{ring}");
}
```

Fíjate en el `mut` delante del parámetro: `item` es ahora el dueño y puede cambiar el texto.

Funciona, pero es incómodo tener que devolver todo lo que pasas. Rust tiene una solución mucho mejor para "usar sin quedarse con el valor": las **referencias**, en la próxima misión.

## Misión

Una pregunta, un código para ordenar y una función que debe devolver el valor que recibe.
