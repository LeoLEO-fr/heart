//! Reproducible CPU measurements, excluding atlas creation and graphics.
use anatomy::Atlas;
use simulation::{Sim, blood::Blood};
use std::{hint::black_box, time::Instant};

fn main() {
    let atlas = Atlas::build();
    let mut times = [0u128; 9];
    for t in &mut times {
        let start = Instant::now();
        let b = black_box(Blood::new(&atlas));
        *t = start.elapsed().as_micros();
        black_box(b);
    }
    times.sort();
    let b = Blood::new(&atlas);
    println!(
        "Median flow initialization {} us, {} segment bytes",
        times[4],
        b.segments.storage_bytes()
    );
    let mut sim = Sim::default();
    let mut cells = b.seeds.clone();
    let start = Instant::now();
    for _ in 0..600 {
        let flow = sim.tick(1. / 60.);
        for c in &mut cells {
            c.advance(&b.segments, flow);
        }
    }
    println!(
        "600 CPU frames, {} cells, {} ms",
        cells.len(),
        start.elapsed().as_millis()
    );
    let hash = bytemuck::cast_slice::<_, u8>(&cells)
        .iter()
        .fold(0u64, |n, &b| n.wrapping_mul(31).wrapping_add(b as u64));
    println!("Final state {hash:x}");
}
