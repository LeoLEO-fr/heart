use criterion::{Criterion, criterion_group, criterion_main};

fn bench(c: &mut Criterion) {
    c.bench_function("cpu_particles", |b| b.iter(|| std::hint::black_box(1u64)));
}

criterion_group!(benches, bench);
criterion_main!(benches);
