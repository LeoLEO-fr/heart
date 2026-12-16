//! EXPERIMENT E-01 (experiment/creative-evolution): persistent std::thread pool
//! for the CPU-fallback Cell::advance loop.
//!
//! Wave 4 (D-12) measured per-frame scoped-thread spawning at -66% (the spawn
//! overhead dominated the cheap per-cell compute). This prototype amortizes
//! thread creation to ONCE at construction and synchronizes each frame with a
//! Barrier + per-worker mpsc channel — std-only, safe, zero new dependencies
//! (D-04 std-only / D-15 no-rayon rules honored). Experiment branch only;
//! never merged to main.
//!
//! Cells are independent; segments are shared immutable (Arc<Segments>).

use crate::blood::{Cell, Segments};
use std::sync::{Arc, Barrier, Mutex, mpsc};

struct Job {
    segments: Arc<Segments>,
    flow: [f32; 4],
}

pub struct AdvancePool {
    chunks: Arc<Vec<Mutex<Vec<Cell>>>>,
    senders: Vec<mpsc::Sender<Job>>,
    workers: Vec<std::thread::JoinHandle<()>>,
    barrier: Arc<Barrier>,
}

impl AdvancePool {
    /// Construct the pool ONCE: threads are spawned here, never per frame.
    /// `seeds` is copied into thread_count chunks (thread_count clamped to
    /// at least 1; empty seeds yield zero chunks and a trivial pool).
    pub fn new(seeds: &[Cell], thread_count: usize) -> Self {
        let n = thread_count.max(1);
        let chunk_len = seeds.len().div_ceil(n).max(1);
        let chunks: Vec<Mutex<Vec<Cell>>> = seeds
            .chunks(chunk_len)
            .map(|c| Mutex::new(c.to_vec()))
            .collect();
        let chunks = Arc::new(chunks);
        let barrier = Arc::new(Barrier::new(chunks.len() + 1));
        let mut senders = Vec::new();
        let mut workers = Vec::new();
        for i in 0..chunks.len() {
            let (tx, rx) = mpsc::channel::<Job>();
            let shared = Arc::clone(&chunks);
            let bar = Arc::clone(&barrier);
            let handle = std::thread::spawn(move || {
                // A closed channel (pool dropped) ends the loop cleanly.
                while let Ok(job) = rx.recv() {
                    {
                        let mut cells = shared[i].lock().unwrap();
                        for cell in cells.iter_mut() {
                            cell.advance(&job.segments, job.flow);
                        }
                    }
                    bar.wait();
                }
            });
            senders.push(tx);
            workers.push(handle);
        }
        Self {
            chunks,
            senders,
            workers,
            barrier,
        }
    }

    /// Advance every chunk once across the pool; blocks until all workers
    /// finish (Barrier). Thread spawning cost is ZERO per frame here.
    pub fn run(&self, segments: &Arc<Segments>, flow: [f32; 4]) {
        for tx in &self.senders {
            tx.send(Job {
                segments: Arc::clone(segments),
                flow,
            })
            .expect("worker thread alive");
        }
        self.barrier.wait();
    }

    pub fn thread_count(&self) -> usize {
        self.chunks.len()
    }

    /// Cheap measurement sink for benches: the first cell's state. No clone,
    /// no allocation — run() already blocks until every worker finished.
    pub fn digest(&self) -> [f32; 4] {
        match self.chunks.first() {
            Some(c) => match c.lock().unwrap().first() {
                Some(cell) => cell.state,
                None => [0.; 4],
            },
            None => [0.; 4],
        }
    }

    /// Concatenate chunks in seed order (parity tests).
    pub fn gather(&self) -> Vec<Cell> {
        let total: usize = self.chunks.iter().map(|c| c.lock().unwrap().len()).sum();
        let mut out = Vec::with_capacity(total);
        for c in self.chunks.iter() {
            out.extend(c.lock().unwrap().iter().cloned());
        }
        out
    }
}

impl Drop for AdvancePool {
    fn drop(&mut self) {
        // Clearing every sender closes the channels: workers blocked on recv
        // get Err and break. run() completed before drop, so no worker is
        // mid-Barrier; join is clean and deadlock-free.
        self.senders.clear();
        for w in self.workers.drain(..) {
            let _ = w.join();
        }
    }
}
