//! Criterion microbench for the CPU-fallback Cell::advance loop (D-12 measure-first).
//! Copies the cpu_particles.rs harness shape EXACTLY — workload constants unchanged
//! per D-02 (600 frames, dt=1/60, 13,345 cells). Times SINGLE-THREAD vs chunked
//! std::thread parallel advance over the SAME workload for direct comparison.

use anatomy::Atlas;
use criterion::{Criterion, criterion_group, criterion_main};
use simulation::Sim;
use simulation::blood::{Blood, Cell, Segments};
use std::hint::black_box;

#[path = "common.rs"]
#[allow(dead_code)]
mod common;

/// Chunked std::thread parallel advance (inline measurement instrument). Calls the
/// SAME Cell::advance per cell (single source of truth — parity-safe). Cells are
/// independent; segments shared immutable. std-only scoped threads, no rayon (D-04/D-15).
fn advance_parallel(cells: &mut [Cell], segments: &Segments, flow: [f32; 4]) {
    let threads = std::thread::available_parallelism()
        .map(|v| v.get())
        .unwrap_or(4)
        .max(1)
        .min(cells.len());
    let chunk = cells.len().div_ceil(threads);
    std::thread::scope(|s| {
        for part in cells.chunks_mut(chunk) {
            s.spawn(move || {
                for cell in part {
                    cell.advance(segments, flow);
                }
            });
        }
    });
}

fn bench(c: &mut Criterion) {
    let atlas = black_box(Atlas::build());
    let blood = black_box(Blood::new(&atlas));
    let mut cells = blood.seeds.clone();

    let sampler = common::ResidentSampler::default();
    let mut group = c.benchmark_group("parallel_advance");
    sampler.start();
    group.bench_function("single_thread", |b| {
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
    group.bench_function("parallel", |b| {
        b.iter(|| {
            for _ in 0..common::PARTICLE_FRAMES {
                let mut sim = Sim::default();
                let flow = sim.tick(common::TICK_DT);
                advance_parallel(&mut cells, &blood.segments, flow);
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
