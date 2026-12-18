#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connects() {
        let spring = station("Spring");
        let creek = station("Creek");
        connect(&spring, &creek);
        assert_eq!(creek.parent_name(), Some(String::from("Spring")));
        assert_eq!(spring.children_names(), vec!["Creek"]);
    }

    #[test]
    fn root_has_no_parent() {
        assert_eq!(station("Spring").parent_name(), None);
    }

    #[test]
    fn walks_to_source() {
        let spring = station("Spring");
        let creek = station("Creek");
        let pond = station("Pond");
        connect(&spring, &creek);
        connect(&creek, &pond);
        assert_eq!(pond.path_to_source(), vec!["Pond", "Creek", "Spring"]);
        assert_eq!(spring.path_to_source(), vec!["Spring"]);
    }

    #[test]
    fn no_cycle() {
        let spring = station("Spring");
        let creek = station("Creek");
        connect(&spring, &creek);
        assert_eq!(Rc::strong_count(&spring), 1);
        assert_eq!(Rc::weak_count(&spring), 1);
        assert_eq!(Rc::strong_count(&creek), 2);
    }

    #[test]
    fn parent_can_go() {
        let creek = station("Creek");
        {
            let spring = station("Spring");
            connect(&spring, &creek);
            assert!(creek.parent_name().is_some());
        }
        assert_eq!(creek.parent_name(), None);
    }
}
