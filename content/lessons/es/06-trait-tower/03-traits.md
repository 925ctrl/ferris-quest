---
title: "Traits"
summary: "Definir un comportamiento compartido e implementarlo para tus tipos."
zone: 6
order: 3
xp: 70
exercises: [trait-quiz, trait-order, trait-shapes]
---

Llevas varias lecciones oyendo la palabra: `Display`, `PartialOrd`, `From`. Ha llegado el piso de la torre donde se explica qué es un **trait**.

Un trait es una lista de métodos con nombre. Un tipo **implementa** el trait cuando da su propia versión de esos métodos. Es una forma de decir "estos tipos distintos saben hacer lo mismo", cada uno a su manera.

## Definir un trait

```rust
pub trait Describe {
    fn describe(&self) -> String;
}
```

Se escribe solo la firma del método, terminada en `;`, sin cuerpo. Es un contrato: cualquier tipo que implemente `Describe` tendrá un método `describe` que recibe `&self` y devuelve un `String`.

## Implementarlo

Con `impl NombreDelTrait for Tipo` das el cuerpo de cada método para ese tipo:

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Wizard {
    name: String,
    level: u32,
}

struct Potion {
    color: String,
}

impl Describe for Wizard {
    fn describe(&self) -> String {
        format!("{}, mago de nivel {}", self.name, self.level)
    }
}

impl Describe for Potion {
    fn describe(&self) -> String {
        format!("una poción {}", self.color)
    }
}

fn main() {
    let w = Wizard { name: String::from("Morgana"), level: 7 };
    let p = Potion { color: String::from("verde") };
    println!("{}", w.describe());
    println!("{}", p.describe());
}
```

Los dos tipos tienen `describe`, pero cada uno lo hace a su modo. Para usar el método se llama como cualquier otro: `w.describe()`.

## El contrato se cumple entero

Si te olvidas de un método, el compilador lo detecta:

```rust compile_fail=E0046
trait Spell {
    fn name(&self) -> String;
    fn cost(&self) -> u32;
}

struct Fireball;

impl Spell for Fireball {
    fn name(&self) -> String {
        String::from("Bola de fuego")
    }
}

fn main() {
    println!("{}", Fireball.name());
}
```

El error dice que falta `cost` en el `impl`. `struct Fireball;` es un struct sin campos: sirve cuando solo te interesan sus métodos.

## También para tipos que no son tuyos

Puedes implementar tu trait para tipos de la biblioteca estándar:

```rust
trait Describe {
    fn describe(&self) -> String;
}

impl Describe for u32 {
    fn describe(&self) -> String {
        format!("{self} monedas")
    }
}

fn main() {
    println!("{}", 50.describe()); // 50 monedas
}
```

La regla es: puedes implementar **tu** trait para cualquier tipo, o cualquier trait para **tu** tipo. Lo que no puedes es implementar un trait ajeno para un tipo ajeno (por ejemplo, `Display` para `Vec`), para que dos bibliotecas no choquen definiendo lo mismo.

## Misión

Una pregunta, unas líneas desordenadas y tres figuras que saben calcular su área.
