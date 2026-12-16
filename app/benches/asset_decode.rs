//! Criterion bench of the full-detail HEART asset parse+decode+maps path
//! (D-13 memoization instrument). Times the CURRENT decode entry point so the
//! before/after medians are comparable (same entry, same printed constant).
//! std-only + criterion; app has no common.rs, so peak RSS is inline (D-04 safe).

use criterion::{Criterion, criterion_group, criterion_main};
use pulse_atlas::exterior::decode_path;
use std::fs;
use std::hint::black_box;

fn peak_rss_kib() -> Option<u64> {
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

fn bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("asset_decode");
    group.bench_function("full_detail_heart", |b| {
        b.iter(|| {
            let (mesh, maps) = decode_path();
            black_box((mesh.indices.len(), maps[0].len()))
        });
    });
    group.finish();

    // Decoded-count constant for before/after comparability (must match).
    let (mesh, _) = decode_path();
    println!("Indices: {}", mesh.indices.len());
    match peak_rss_kib() {
        Some(n) => println!("Peak RSS (VmHWM): {n} kB"),
        None => println!("Peak RSS (VmHWM): N/A"),
    }
}

criterion_group!(benches, bench);
criterion_main!(benches);
