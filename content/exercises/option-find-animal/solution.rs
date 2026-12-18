pub struct Animal {
    pub name: String,
    pub age: u32,
}

/// The age of the animal with that name, if it is on the farm.
pub fn age_of(animals: &[Animal], name: &str) -> Option<u32> {
    for animal in animals {
        if animal.name == name {
            return Some(animal.age);
        }
    }
    None
}

/// A sentence about the animal with that name.
pub fn describe(animals: &[Animal], name: &str) -> String {
    match age_of(animals, name) {
        Some(age) => format!("{name} tiene {age} años"),
        None => format!("{name} no está en la granja"),
    }
}
