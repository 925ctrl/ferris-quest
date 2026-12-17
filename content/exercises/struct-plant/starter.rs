pub struct Crop {
    pub name: String,
    pub days_left: u32,
}

/// A new crop with that name and days until harvest.
pub fn plant(name: &str, days_left: u32) -> Crop {
    // Your code here
    todo!("plant {name} for {days_left} days")
}

/// One day closer to harvest, never below 0.
pub fn water(crop: &mut Crop) {
    // Your code here
    todo!("water {}", crop.name)
}
