#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::pin::{Pin, pin};
    use std::rc::Rc;
    use std::task::{Context, Waker};

    /// Runs the future and also says how many polls it needed.
    fn run_counting<F: Future>(future: F) -> (F::Output, usize) {
        let mut future = pin!(future);
        let mut cx = Context::from_waker(Waker::noop());
        let mut polls = 0;
        loop {
            polls += 1;
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
                return (value, polls);
            }
        }
    }

    #[test]
    fn sums_numbers() {
        assert_eq!(run_counting(tally(&[1, 2, 3, 4], 2)).0, 10);
        assert_eq!(run_counting(tally(&[], 3)).0, 0);
    }

    #[test]
    fn yields_every_chunk() {
        let ten: Vec<u64> = (1..=10).collect();
        assert_eq!(run_counting(tally(&ten, 3)), (55, 4));
        assert_eq!(run_counting(tally(&ten[..9], 3)), (45, 4));
        assert_eq!(run_counting(tally(&ten, 1)), (55, 11));
    }

    #[test]
    fn zero_never_yields() {
        let many: Vec<u64> = (1..=100).collect();
        assert_eq!(run_counting(tally(&many, 0)), (5050, 1));
    }

    #[test]
    fn shares_the_thread() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut queue: VecDeque<Pin<Box<dyn Future<Output = ()>>>> = VecDeque::new();
        let sum_log = Rc::clone(&log);
        queue.push_back(Box::pin(async move {
            let numbers: Vec<u64> = (1..=6).collect();
            let total = tally(&numbers, 2).await;
            sum_log.borrow_mut().push(format!("sum {total}"));
        }));
        let watch_log = Rc::clone(&log);
        queue.push_back(Box::pin(async move {
            watch_log.borrow_mut().push(String::from("lookout"));
        }));
        let mut cx = Context::from_waker(Waker::noop());
        while let Some(mut task) = queue.pop_front() {
            if task.as_mut().poll(&mut cx).is_pending() {
                queue.push_back(task);
            }
        }
        assert_eq!(*log.borrow(), vec!["lookout", "sum 21"]);
    }

    #[test]
    fn tallies_groups() {
        let groups = vec![vec![1, 2, 3], vec![], vec![10, 20]];
        assert_eq!(run_counting(tally_all(&groups, 2)), (vec![6, 0, 30], 3));
        assert_eq!(run_counting(tally_all(&[], 2)), (vec![], 1));
    }
}
