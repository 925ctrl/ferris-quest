pub struct Animal {
    pub name: String,
    pub age: u32,
}

/// The age of the animal with that name, if it is on the farm.
pub fn age_of(animals: &[Animal], name: &str) -> Option<u32> {
    // Your code here
    todo!("look for {name} among {} animals", animals.len())
}

/// A sentence about the animal with that name.
pub fn describe(animals: &[Animal], name: &str) -> String {
    // Your code here
    todo!("describe {name} among {} animals", animals.len())
}
