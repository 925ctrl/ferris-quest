use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Station {
    pub name: String,
    parent: RefCell<Weak<Station>>,
    children: RefCell<Vec<Rc<Station>>>,
}

/// A new station with no parent and no children.
pub fn station(name: &str) -> Rc<Station> {
    Rc::new(Station {
        name: name.to_string(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

/// Makes `child` a tributary of `parent`.
pub fn connect(parent: &Rc<Station>, child: &Rc<Station>) {
    parent.children.borrow_mut().push(Rc::clone(child));
    *child.parent.borrow_mut() = Rc::downgrade(parent);
}

impl Station {
    pub fn parent_name(&self) -> Option<String> {
        self.parent.borrow().upgrade().map(|p| p.name.clone())
    }

    pub fn children_names(&self) -> Vec<String> {
        self.children.borrow().iter().map(|c| c.name.clone()).collect()
    }

    /// The names from this station up to the root.
    pub fn path_to_source(&self) -> Vec<String> {
        let mut path = vec![self.name.clone()];
        let mut current = self.parent.borrow().upgrade();
        while let Some(station) = current {
            path.push(station.name.clone());
            current = station.parent.borrow().upgrade();
        }
        path
    }
}
