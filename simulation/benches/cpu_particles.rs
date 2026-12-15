//! Criterion bench of 600 CPU frames of Cell::advance over all seeds
//! (D-02 hot path). Mirrors simulation/examples/performance.rs (D-01/D-11).

use anatomy::Atlas;
use criterion::{Criterion, criterion_group, criterion_main};
use simulation::Sim;
use simulation::blood::Blood;
use std::hint::black_box;

#[path = "common.rs"]
#[allow(dead_code)]
mod common;

fn bench(c: &mut Criterion) {
    let atlas = black_box(Atlas::build());
    let blood = black_box(Blood::new(&atlas));
    let mut cells = blood.seeds.clone();

    let sampler = common::ResidentSampler::default();
    let mut group = c.benchmark_group("cpu_particles");
    sampler.start();
    group.bench_function("600_frames", |b| {
        b.iter(|| {
            for _ in 0..common::PARTICLE_FRAMES {
                let mut sim = Sim::default();
                let flow = sim.tick(common::TICK_DT);
                for cell in &mut cells {
                    cell.advance(&blood.segments, flow);
                }
            }
            black_box(cells.as_ptr())
        });
    });
    sampler.stop();
    group.finish();

    println!("Cells: {}", cells.len());
    println!("Resident sampler max: {} KiB", sampler.max_kib());
    common::print_peak_rss();
}

criterion_group!(benches, bench);
criterion_main!(benches);
