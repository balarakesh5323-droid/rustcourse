use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

/// Bounded multi-threaded worker pool with graceful shutdown on `Drop`.
pub struct ThreadPool {
    workers: Vec<Option<thread::JoinHandle<()>>>,
    sender: Option<mpsc::Sender<Job>>,
    completed: Arc<AtomicUsize>,
    shutdown_flag: Arc<AtomicBool>,
}

impl ThreadPool {
    pub fn new(size: usize) -> Result<Self, &'static str> {
        if size == 0 {
            return Err("thread pool size must be >= 1");
        }
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let completed = Arc::new(AtomicUsize::new(0));
        let shutdown_flag = Arc::new(AtomicBool::new(false));
        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            let rx = Arc::clone(&receiver);
            let done = Arc::clone(&completed);
            let handle = thread::Builder::new()
                .name(format!("worker-{id}"))
                .spawn(move || {
                    loop {
                        // Lock ONLY long enough to pull one job from `rx`, then drop guard
                        // BEFORE executing the job so workers run in parallel!
                        let msg = {
                            let guard = rx.lock().unwrap_or_else(|p| p.into_inner());
                            guard.recv()
                        };
                        match msg {
                            Ok(job) => {
                                job();
                                done.fetch_add(1, Ordering::Release);
                            }
                            Err(_) => break, // Channel closed -> exit gracefully
                        }
                    }
                })
                .map_err(|_| "failed to spawn worker thread")?;
            workers.push(Some(handle));
        }

        Ok(Self {
            workers,
            sender: Some(sender),
            completed,
            shutdown_flag,
        })
    }

    pub fn execute<F>(&self, job: F) -> Result<(), &'static str>
    where
        F: FnOnce() + Send + 'static,
    {
        if self.shutdown_flag.load(Ordering::Acquire) {
            return Err("thread pool is shutting down");
        }
        let sender = self.sender.as_ref().ok_or("thread pool closed")?;
        sender.send(Box::new(job)).map_err(|_| "worker channel disconnected")
    }

    pub fn completed_jobs(&self) -> usize {
        self.completed.load(Ordering::Acquire)
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        self.shutdown_flag.store(true, Ordering::Release);
        drop(self.sender.take());
        for handle in &mut self.workers {
            if let Some(h) = handle.take() {
                let _ = h.join();
            }
        }
    }
}

/// Compile-time assertions verifying `Send` and `Sync` traits on `ThreadPool`.
const _: () = {
    const fn assert_send<T: Send>() {}
    const fn assert_sync<T: Sync>() {}
    let _ = assert_send::<ThreadPool>;
    let _ = assert_sync::<ThreadPool>;
};

/// Ordered lock acquisition helper preventing AB-BA deadlocks across two mutexes.
pub fn transfer_ordered(from: &Mutex<i64>, to: &Mutex<i64>, amount: i64) -> bool {
    let from_ptr = from as *const Mutex<i64> as usize;
    let to_ptr = to as *const Mutex<i64> as usize;
    if from_ptr == to_ptr {
        return true;
    }
    let (mut g1, mut g2) = if from_ptr < to_ptr {
        (
            from.lock().unwrap_or_else(|p| p.into_inner()),
            to.lock().unwrap_or_else(|p| p.into_inner()),
        )
    } else {
        (
            to.lock().unwrap_or_else(|p| p.into_inner()),
            from.lock().unwrap_or_else(|p| p.into_inner()),
        )
    };
    let (src, dst) = if from_ptr < to_ptr {
        (&mut *g1, &mut *g2)
    } else {
        (&mut *g2, &mut *g1)
    };
    if *src < amount {
        return false;
    }
    *src -= amount;
    *dst += amount;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_pool_processes_all_jobs_and_joins_on_drop() {
        let total = Arc::new(AtomicUsize::new(0));
        {
            let pool = ThreadPool::new(4).expect("pool");
            for i in 1..=20 {
                let t = Arc::clone(&total);
                pool.execute(move || {
                    t.fetch_add(i, Ordering::Relaxed);
                })
                .expect("submit");
            }
        } // `Drop` drains and joins all workers before this line!
        assert_eq!(total.load(Ordering::SeqCst), 210);
    }

    #[test]
    fn ordered_locking_avoids_abba_deadlock() {
        let a = Arc::new(Mutex::new(100));
        let b = Arc::new(Mutex::new(100));
        let a1 = Arc::clone(&a);
        let b1 = Arc::clone(&b);
        let t1 = thread::spawn(move || {
            for _ in 0..50 {
                transfer_ordered(&a1, &b1, 1);
            }
        });
        let a2 = Arc::clone(&a);
        let b2 = Arc::clone(&b);
        let t2 = thread::spawn(move || {
            for _ in 0..50 {
                transfer_ordered(&b2, &a2, 1);
            }
        });
        t1.join().expect("t1");
        t2.join().expect("t2");
        assert_eq!(*a.lock().unwrap() + *b.lock().unwrap(), 200);
    }
}
