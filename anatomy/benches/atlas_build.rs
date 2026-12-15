//! Criterion bench of Atlas::build() (procedural graph construction) and
//! Mesh::vessels construction (D-02 hot paths; closes the unmeasured startup-cost
//! gap from CONCERNS.md). Mesh::realistic_vessels exists but is NOT timed here
//! (keep the suite small; noted for the baseline doc's config section).

use anatomy::{Atlas, Mesh};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

#[path = "common.rs"]
#[allow(dead_code)]
mod common;

fn bench(c: &mut Criterion) {
    let sampler = common::ResidentSampler::default();

    // Procedural atlas/graph construction hot path.
    sampler.start();
    c.bench_function("atlas_build", |b| b.iter(|| black_box(Atlas::build())));
    sampler.stop();

    // Vessel mesh construction: fixture Atlas built ONCE outside the timed region.
    let atlas = black_box(Atlas::build());
    sampler.start();
    c.bench_function("mesh_vessels", |b| {
        b.iter(|| black_box(Mesh::vessels(&atlas, true)));
    });
    sampler.stop();

    println!("Resident sampler max: {} KiB", sampler.max_kib());
    common::print_peak_rss();
}

criterion_group!(benches, bench);
criterion_main!(benches);
