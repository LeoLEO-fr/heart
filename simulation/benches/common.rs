//! Safe memory-metric helpers for simulation bench targets (D-04, D-08).
//! std-only procfs parsing; the counting-GlobalAlloc pattern is rejected because
//! implementing that trait is not possible in safe Rust (D-08). Never panics:
//! callers get Option/N/A.

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::thread;
use std::time::Duration;

/// Workload constants mirroring simulation/examples/performance.rs exactly (D-11).
pub const PARTICLE_FRAMES: usize = 600;
pub const TICK_DT: f32 = 1.0 / 60.0;

/// Cumulative high-water mark of resident set since process start (Linux proc(5)).
/// One bench target = one process = one clean per-workload figure.
pub fn peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            let value = rest.trim();
            let num = value.strip_suffix("kB")?.trim();
            return num.parse::<u64>().ok();
        }
    }
    None
}

/// Approximate resident memory right now: /proc/self/statm field 2 is resident
/// pages (4 KiB pages on x86_64 Linux). Returns KiB; None on any failure.
pub fn resident_kib_sample() -> Option<u64> {
    let statm = fs::read_to_string("/proc/self/statm").ok()?;
    let mut fields = statm.split_whitespace();
    fields.next()?; // program size in pages
    let resident_pages: u64 = fields.next()?.parse().ok()?;
    Some(resident_pages.saturating_mul(4))
}

/// D-08 safe fallback for allocation/memory metrics: samples resident pages
/// roughly every 10 ms while enabled and tracks the maximum observed KiB.
#[derive(Default)]
pub struct ResidentSampler {
    enabled: Arc<AtomicBool>,
    max_kib: Arc<AtomicU64>,
}

impl ResidentSampler {
    pub fn start(&self) {
        if self.enabled.load(Relaxed) {
            return;
        }
        self.enabled.store(true, Relaxed);
        let enabled = Arc::clone(&self.enabled);
        let max_kib = Arc::clone(&self.max_kib);
        thread::spawn(move || {
            while enabled.load(Relaxed) {
                if let Some(kib) = resident_kib_sample() {
                    max_kib.fetch_max(kib, Relaxed);
                }
                thread::sleep(Duration::from_millis(10));
            }
        });
    }

    pub fn stop(&self) {
        self.enabled.store(false, Relaxed);
    }

    pub fn reset(&self) {
        self.max_kib.store(0, Relaxed);
    }

    pub fn max_kib(&self) -> u64 {
        self.max_kib.load(Relaxed)
    }
}

/// Prints the peak-RSS line required by MEM-02 (numeric kB, or graceful N/A).
pub fn print_peak_rss() {
    match peak_rss_kib() {
        Some(n) => println!("Peak RSS (VmHWM): {n} kB"),
        None => println!("Peak RSS (VmHWM): N/A"),
    }
}
