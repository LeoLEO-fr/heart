//! EXPERIMENT E-01 tests: persistent-pool parity + determinism + clean shutdown
//! (headless, std-only). The pool must produce BIT-IDENTICAL cell states to
//! the sequential single-thread advance — parity is the adoption gate.

use anatomy::Atlas;
use simulation::Sim;
use simulation::blood::Blood;
use simulation::parallel::AdvancePool;
use std::sync::Arc;

#[test]
fn pool_advance_matches_sequential_bit_identically() {
    let atlas = Atlas::build();
    let blood = Blood::new(&atlas);
    let mut sequential = blood.seeds.clone();
    let segments = Arc::new(blood.segments);
    let pool = AdvancePool::new(&sequential, 8);
    assert_eq!(pool.thread_count(), 8);
    for _ in 0..120 {
        let mut sim = Sim::default();
        let flow = sim.tick(1. / 60.);
        for cell in &mut sequential {
            cell.advance(&segments, flow);
        }
        pool.run(&segments, flow);
    }
    let pooled = pool.gather();
    assert_eq!(sequential.len(), pooled.len());
    for (a, b) in sequential.iter().zip(pooled.iter()) {
        assert_eq!(a.state, b.state, "cell state mismatch");
        assert_eq!(a.pos, b.pos, "cell position mismatch");
    }
}

#[test]
fn pool_is_deterministic_across_construction() {
    let atlas = Atlas::build();
    let blood = Blood::new(&atlas);
    let segments = Arc::new(blood.segments);
    let run = |threads: usize| -> Vec<[f32; 4]> {
        let pool = AdvancePool::new(&blood.seeds, threads);
        for _ in 0..30 {
            let mut sim = Sim::default();
            let flow = sim.tick(1. / 60.);
            pool.run(&segments, flow);
        }
        pool.gather().iter().map(|c| c.state).collect()
    };
    assert_eq!(run(5), run(5));
}

#[test]
fn pool_thread_counts_diverse_but_parity_holds() {
    let atlas = Atlas::build();
    let blood = Blood::new(&atlas);
    let segments = Arc::new(blood.segments);
    let mut sequential = blood.seeds.clone();
    for _ in 0..30 {
        let mut sim = Sim::default();
        let flow = sim.tick(1. / 60.);
        for cell in &mut sequential {
            cell.advance(&segments, flow);
        }
    }
    for threads in [1, 3, 12] {
        let pool = AdvancePool::new(&blood.seeds, threads);
        for _ in 0..30 {
            let mut sim = Sim::default();
            let flow = sim.tick(1. / 60.);
            pool.run(&segments, flow);
        }
        let pooled = pool.gather();
        assert_eq!(sequential.len(), pooled.len());
        for (a, b) in sequential.iter().zip(pooled.iter()) {
            assert_eq!(a.state, b.state, "threads={threads} parity mismatch");
        }
    }
}

#[test]
fn pool_shutdown_joins_cleanly() {
    let blood = Blood::new(&Atlas::build());
    let segments = Arc::new(blood.segments);
    let pool = AdvancePool::new(&blood.seeds, 4);
    let mut sim = Sim::default();
    pool.run(&segments, sim.tick(1. / 60.));
    drop(pool); // must join every worker without deadlock or panic
}

#[test]
fn empty_seed_pool_is_trivial() {
    let blood = Blood::new(&Atlas::build());
    let segments = Arc::new(blood.segments);
    let pool = AdvancePool::new(&[], 4);
    assert_eq!(pool.thread_count(), 0);
    let mut sim = Sim::default();
    pool.run(&segments, sim.tick(1. / 60.)); // no workers, barrier trivial
    assert_eq!(pool.digest(), [0.; 4]);
}
