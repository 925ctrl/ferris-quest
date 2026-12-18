#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::pin::pin;
    use std::rc::Rc;

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
                return value;
            }
        }
    }

    fn two_step(name: &'static str, log: &Rc<RefCell<Vec<String>>>) -> impl Future<Output = ()> + 'static {
        let log = Rc::clone(log);
        async move {
            log.borrow_mut().push(format!("{name}1"));
            yield_now().await;
            log.borrow_mut().push(format!("{name}2"));
        }
    }

    #[test]
    fn spawns_and_counts() {
        let mut executor = Executor::new();
        executor.spawn(async {});
        executor.spawn(async {});
        assert_eq!(executor.pending(), 2);
        executor.run();
        assert_eq!(executor.pending(), 0);
    }

    #[test]
    fn interleaves_tasks() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut executor = Executor::new();
        executor.spawn(two_step("a", &log));
        executor.spawn(two_step("b", &log));
        executor.run();
        assert_eq!(*log.borrow(), vec!["a1", "b1", "a2", "b2"]);
    }

    #[test]
    fn counts_polls() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut executor = Executor::new();
        executor.spawn(two_step("a", &log));
        executor.spawn(two_step("b", &log));
        assert_eq!(executor.run(), 4);
        executor.spawn(async {});
        assert_eq!(executor.run(), 1);
    }

    #[test]
    fn joins_all_in_order() {
        async fn after(pauses: u32, value: &'static str) -> &'static str {
            for _ in 0..pauses {
                yield_now().await;
            }
            value
        }
        let futures: Vec<Pin<Box<dyn Future<Output = &'static str>>>> =
            vec![Box::pin(after(3, "slow")), Box::pin(after(0, "fast")), Box::pin(after(1, "mid"))];
        assert_eq!(block_on(join_all(futures)), vec!["slow", "fast", "mid"]);
        assert!(block_on(join_all::<u8>(Vec::new())).is_empty());
    }

    #[test]
    fn join_all_interleaves() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let futures: Vec<Pin<Box<dyn Future<Output = ()>>>> =
            vec![Box::pin(two_step("x", &log)), Box::pin(two_step("y", &log))];
        block_on(join_all(futures));
        assert_eq!(*log.borrow(), vec!["x1", "y1", "x2", "y2"]);
    }
}
