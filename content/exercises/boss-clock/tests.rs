#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::pin::pin;
    use std::task::Waker;

    type Log = Rc<RefCell<Vec<String>>>;

    fn note(log: &Log, clock: &Clock, what: &str) {
        log.borrow_mut().push(format!("{what} at {}", clock.now()));
    }

    #[test]
    fn sleep_waits_for_deadline() {
        let clock = Clock::new();
        let mut nap = pin!(clock.sleep(2));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(nap.as_mut().poll(&mut cx).is_pending());
        clock.now.set(1);
        assert!(nap.as_mut().poll(&mut cx).is_pending());
        clock.now.set(2);
        assert!(nap.as_mut().poll(&mut cx).is_ready());
        let mut instant = pin!(clock.sleep(0));
        assert!(instant.as_mut().poll(&mut cx).is_ready());
    }

    #[test]
    fn runs_in_virtual_time() {
        let clock = Clock::new();
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let (c1, l1) = (clock.clone(), Rc::clone(&log));
        let (c2, l2) = (clock.clone(), Rc::clone(&log));
        let tasks: Vec<Task> = vec![
            Box::pin(async move {
                c1.sleep(3).await;
                note(&l1, &c1, "a");
            }),
            Box::pin(async move {
                c2.sleep(1).await;
                note(&l2, &c2, "b");
                c2.sleep(1).await;
                note(&l2, &c2, "b");
            }),
        ];
        assert_eq!(run(&clock, tasks), 3);
        assert_eq!(*log.borrow(), vec!["b at 1", "b at 2", "a at 3"]);
    }

    #[test]
    fn same_tick_keeps_task_order() {
        let clock = Clock::new();
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let mut tasks: Vec<Task> = Vec::new();
        for name in ["x", "y", "z"] {
            let (c, l) = (clock.clone(), Rc::clone(&log));
            tasks.push(Box::pin(async move {
                c.sleep(2).await;
                note(&l, &c, name);
            }));
        }
        assert_eq!(run(&clock, tasks), 2);
        assert_eq!(*log.borrow(), vec!["x at 2", "y at 2", "z at 2"]);
    }

    #[test]
    fn no_sleep_no_time() {
        let clock = Clock::new();
        assert_eq!(run(&clock, vec![Box::pin(async {}), Box::pin(async {})]), 0);
        assert_eq!(run(&clock, Vec::new()), 0);
    }

    #[test]
    fn timeout_in_time() {
        let clock = Clock::new();
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let (c, l) = (clock.clone(), Rc::clone(&log));
        let tasks: Vec<Task> = vec![Box::pin(async move {
            let result = timeout(&c, 5, async {
                c.sleep(3).await;
                "message"
            })
            .await;
            note(&l, &c, &format!("{result:?}"));
        })];
        assert_eq!(run(&clock, tasks), 3);
        assert_eq!(*log.borrow(), vec!["Some(\"message\") at 3"]);
    }

    #[test]
    fn timeout_cancels() {
        let clock = Clock::new();
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let (c, l) = (clock.clone(), Rc::clone(&log));
        let tasks: Vec<Task> = vec![Box::pin(async move {
            let result = timeout(&c, 2, async {
                c.sleep(10).await;
                note(&l, &c, "slow bridge");
            })
            .await;
            note(&l, &c, &format!("{result:?}"));
        })];
        assert_eq!(run(&clock, tasks), 2);
        assert_eq!(*log.borrow(), vec!["None at 2"]);
    }
}
