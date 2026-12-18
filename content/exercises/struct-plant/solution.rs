pub struct Crop {
    pub name: String,
    pub days_left: u32,
}

/// A new crop with that name and days until harvest.
pub fn plant(name: &str, days_left: u32) -> Crop {
    Crop {
        name: String::from(name),
        days_left,
    }
}

/// One day closer to harvest, never below 0.
pub fn water(crop: &mut Crop) {
    if crop.days_left > 0 {
        crop.days_left -= 1;
    }
}
