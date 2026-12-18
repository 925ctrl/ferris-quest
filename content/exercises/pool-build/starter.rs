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

/// One worker: takes tasks until the channel closes, counting each finished one in `done`.
fn spawn_worker(receiver: Arc<Mutex<Receiver<Job>>>, done: Arc<AtomicUsize>) -> JoinHandle<()> {
    // Your code here
    thread::spawn(move || todo!("work with {receiver:?} and {done:?}"))
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        // Your code here
        todo!("a pool of {size} workers using {:?}", spawn_worker as fn(_, _) -> _)
    }

    pub fn size(&self) -> usize {
        // Your code here
        todo!("{}", self.workers.len())
    }

    pub fn execute<F: FnOnce() + Send + 'static>(&self, job: F) {
        // Your code here
        let _job = job;
        todo!("send the job through {:?}", self.sender)
    }

    /// How many tasks have finished so far.
    pub fn completed(&self) -> usize {
        // Your code here
        todo!("{:?}", self.done.load(Ordering::SeqCst))
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // Your code here: close the channel and wait for every worker.
    }
}

/// Computes `f` of every input on the pool; results in input order.
pub fn map_parallel(pool: &ThreadPool, inputs: Vec<u64>, f: fn(u64) -> u64) -> Vec<u64> {
    // Your code here
    todo!("map {inputs:?} on {} workers with {f:?} and {:?}", pool.size(), mpsc::channel::<u64>())
}
