---
title: "Weak<T> y ciclos"
summary: "Referencias que no son dueñas, para árboles con padres y sin fugas de memoria."
zone: 7
order: 9
xp: 80
exercises: [weak-quiz, weak-fill, weak-river]
---

`Rc` libera el valor cuando el contador de dueños llega a 0. Pero ¿qué pasa si dos valores son dueños el uno del otro? Ninguno llega nunca a 0, y la memoria no se libera jamás. Es una **fuga de memoria**, y Rust no la impide por sí solo. La solución es `Weak<T>`.

## El problema de los ciclos

Imagina el río como un árbol: el nacimiento tiene afluentes, y cada afluente tiene los suyos. Los padres deben ser dueños de sus hijos (si el río desaparece, sus afluentes también). Pero a veces un hijo necesita saber quién es su padre. Si el hijo fuera **dueño** del padre con un `Rc`, tendrías un ciclo: el padre tiene al hijo y el hijo tiene al padre. Sus contadores nunca bajarían a 0.

## `Weak`: mirar sin ser dueño

`Weak<T>` es una referencia a un valor de un `Rc` que **no cuenta como dueño**. No mantiene el valor vivo. Por eso, para usarlo hay que preguntar primero si sigue existiendo:

- `Rc::downgrade(&rc)` crea un `Weak` a partir de un `Rc`.
- `weak.upgrade()` devuelve un `Option<Rc<T>>`: `Some` si el valor sigue vivo, `None` si ya se liberó.

```rust
use std::rc::Rc;

fn main() {
    let lake = Rc::new(String::from("Lago Azul"));
    let glance = Rc::downgrade(&lake);

    println!("{:?}", glance.upgrade()); // Some("Lago Azul")
    println!("dueños: {}, miradas: {}", Rc::strong_count(&lake), Rc::weak_count(&lake)); // 1, 1

    drop(lake);
    println!("{:?}", glance.upgrade()); // None
}
```

`drop(valor)` suelta un valor antes de que acabe su ámbito. El `Weak` no impidió que el lago se liberara: solo nos deja comprobar si sigue ahí.

## Un árbol con padres

La receta habitual: los padres guardan a sus hijos con `Rc` (son dueños), y los hijos guardan a su padre con `Weak` (solo miran). Todo dentro de `RefCell`, porque los enlaces se cambian después de crear los nodos:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn node(name: &str) -> Rc<Node> {
    Rc::new(Node {
        name: String::from(name),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn main() {
    let source = node("Manantial");
    let creek = node("Arroyo");

    source.children.borrow_mut().push(Rc::clone(&creek));
    *creek.parent.borrow_mut() = Rc::downgrade(&source);

    let parent = creek.parent.borrow().upgrade();
    println!("{} nace en {:?}", creek.name, parent.map(|p| p.name.clone())); // Some("Manantial")
    println!("hijos de {}: {}", source.name, source.children.borrow().len()); // 1

    println!("dueños del manantial: {}", Rc::strong_count(&source)); // 1
    println!("dueños del arroyo: {}", Rc::strong_count(&creek)); // 2
}
```

- `Weak::new()` crea un `Weak` que no apunta a nada: un hijo recién creado aún no tiene padre.
- El manantial tiene **un** dueño (la variable `source`): el arroyo solo lo mira.
- El arroyo tiene **dos** dueños: la variable `creek` y la lista de hijos del manantial.

Cuando `source` desaparezca, su contador llegará a 0, se liberará, y con él su lista de hijos. Sin ciclos, sin fugas.

## Resumen de los smart pointers

- `Box<T>`: un dueño, el valor en el heap. Para tipos recursivos y trait objects.
- `Rc<T>`: varios dueños, solo lectura.
- `RefCell<T>`: mutabilidad interior, reglas comprobadas al ejecutar.
- `Rc<RefCell<T>>`: varios dueños que pueden cambiar el valor.
- `Weak<T>`: mirar un `Rc` sin ser dueño, para romper ciclos.

## Misión

Una pregunta, dos huecos y el mapa de los afluentes del río.
