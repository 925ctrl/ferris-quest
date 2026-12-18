use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

pub type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
    done: Arc<AtomicUsize>,
}

fn spawn_worker(receiver: Arc<Mutex<Receiver<Job>>>, done: Arc<AtomicUsize>) -> JoinHandle<()> {
    thread::spawn(move || {
        loop {
            let message = receiver.lock().unwrap().recv();
            match message {
                Ok(job) => {
                    job();
                    done.fetch_add(1, Ordering::SeqCst);
                }
                Err(_) => break,
            }
        }
    })
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "pool needs at least one worker");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let done = Arc::new(AtomicUsize::new(0));
        let workers = (0..size).map(|_| spawn_worker(Arc::clone(&receiver), Arc::clone(&done))).collect();
        ThreadPool { workers, sender: Some(sender), done }
    }

    pub fn size(&self) -> usize {
        self.workers.len()
    }

    pub fn execute<F: FnOnce() + Send + 'static>(&self, job: F) {
        if let Some(sender) = &self.sender {
            sender.send(Box::new(job)).unwrap();
        }
    }

    /// How many tasks have finished so far.
    pub fn completed(&self) -> usize {
        self.done.load(Ordering::SeqCst)
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());
        for worker in self.workers.drain(..) {
            worker.join().unwrap();
        }
    }
}

/// Computes `f` of every input on the pool; results in input order.
pub fn map_parallel(pool: &ThreadPool, inputs: Vec<u64>, f: fn(u64) -> u64) -> Vec<u64> {
    let (tx, rx) = mpsc::channel();
    let n = inputs.len();
    for (i, x) in inputs.into_iter().enumerate() {
        let tx = tx.clone();
        pool.execute(move || tx.send((i, f(x))).unwrap());
    }
    let mut results: Vec<(usize, u64)> = rx.iter().take(n).collect();
    results.sort();
    results.into_iter().map(|(_, value)| value).collect()
}
