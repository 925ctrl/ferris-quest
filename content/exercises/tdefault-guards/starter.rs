pub trait Guard {
    fn name(&self) -> String;
    fn power(&self) -> u32;

    fn title(&self) -> String {
        // Your code here: use self.name() and self.power()
        todo!()
    }

    fn can_stop(&self, attack: u32) -> bool {
        // Your code here
        todo!("can it stop {attack}?")
    }
}

pub struct Knight {
    pub name: String,
    pub level: u32,
}

pub struct Golem;

impl Guard for Knight {
    fn name(&self) -> String {
        // Your code here
        todo!("{}", self.name)
    }

    fn power(&self) -> u32 {
        // Your code here
        todo!("{}", self.level)
    }
}

impl Guard for Golem {
    fn name(&self) -> String {
        // Your code here
        todo!()
    }

    fn power(&self) -> u32 {
        // Your code here
        todo!()
    }

    // Your code here: the golem has its own can_stop
}
