//! Criterion bench of Blood::new(&Atlas) init latency (D-02 hot path).
//! Workload mirrors simulation/examples/performance.rs (kept untouched, D-01/D-11).

use anatomy::Atlas;
use criterion::{Criterion, criterion_group, criterion_main};
use simulation::blood::Blood;
use std::hint::black_box;

#[path = "common.rs"]
#[allow(dead_code)] // shared helper module; particle constants unused here
mod common;

fn bench(c: &mut Criterion) {
    // Fixture built ONCE outside the timed region (performance.rs parity).
    let atlas = black_box(Atlas::build());
    let sampler = common::ResidentSampler::default();

    let mut group = c.benchmark_group("blood_init");
    sampler.start();
    group.bench_function("Blood::new", |b| {
        b.iter(|| black_box(Blood::new(&atlas)));
    });
    sampler.stop();
    group.finish();

    let blood = black_box(Blood::new(&atlas));
    println!("Segment bytes: {}", blood.segments.storage_bytes());
    println!("Resident sampler max: {} KiB", sampler.max_kib());
    common::print_peak_rss();
}

criterion_group!(benches, bench);
criterion_main!(benches);
