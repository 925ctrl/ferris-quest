pub trait Guard {
    fn name(&self) -> String;
    fn power(&self) -> u32;

    fn title(&self) -> String {
        format!("{} ({})", self.name(), self.power())
    }

    fn can_stop(&self, attack: u32) -> bool {
        self.power() >= attack
    }
}

pub struct Knight {
    pub name: String,
    pub level: u32,
}

pub struct Golem;

impl Guard for Knight {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn power(&self) -> u32 {
        self.level * 10
    }
}

impl Guard for Golem {
    fn name(&self) -> String {
        String::from("Golem")
    }

    fn power(&self) -> u32 {
        50
    }

    fn can_stop(&self, attack: u32) -> bool {
        attack < 100
    }
}
