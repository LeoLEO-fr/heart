# 02-METRICS-parallel.md — D-12 parallel CPU-fallback advance (Wave 4 / plan 02-04)

**Phase:** 02-aggressive-safe-optimization · **Plan:** 02-04 · **Date:** 2026-12-16
**Requirements:** PERF-02, SAFETY-01, VER-01 · **Decision:** D-12 (measure-first)

## DECISION: REJECTED — documented negative result

The chunked std::thread parallel CPU-fallback advance was measured and **NOT adopted**. The parallel
path is significantly SLOWER than single-thread; the deterministic D-12 rule fails on both conditions.
No adoption code landed — `simulation/src/blood.rs` and `app/src/renderer.rs` are UNTOUCHED (the
parallel advance was implemented inline in the bench purely as the measurement instrument).

## Measured numbers (full statistical Criterion runs, D-02 — SAME bench, sequential/isolated)

Bench: `cargo bench --workspace --locked --bench parallel_advance` (DEFAULT statistics). Workload
constants IDENTICAL to cpu_particles per D-02: 600 frames, dt=1/60, 13,345 cells (`Cells: 13345` printed).

| Path | Median | CI | Throughput (13,345×600 / median) |
|---|---|---|---|
| single_thread | 92.747 ms | [92.392, 93.201] | ≈ 86.3M cells/s |
| parallel (12-core chunked) | 154.07 ms | [153.50, 154.79] | ≈ 52.0M cells/s |

- improvement_pct = (92.747 − 154.07) / 92.747 × 100 = **−66.1%** (parallel is 66% SLOWER).
- Peak RSS: single-thread run 18,848 kB; parallel run 21,692 kB (thread stacks + chunk overhead).

## Decision rule application (D-12, deterministic — no executor judgment)

ADOPT requires BOTH: (1) parallel CI upper < single-thread CI lower (parallel faster, non-overlapping),
AND (2) improvement_pct >= 5.

- Condition (1): parallel CI [153.50, 154.79] is entirely ABOVE single-thread CI [92.392, 93.201] — the
  CIs do not overlap, but in the WRONG direction (parallel slower). Condition (1) FAILS.
- Condition (2): improvement_pct = −66.1% < 5. Condition (2) FAILS.

Both fail → REJECT. The bench is KEPT (it documents the measurement); no adoption edit to revert
(none was made — blood.rs/renderer.rs untouched).

## Why not adopted (root cause)

Per-frame thread spawning dominates: the workload advances cells across 600 frames, and the chunked
parallel path spawns ~12 scoped threads PER FRAME (≈7,200 thread spawns + joins over the run). The spawn/
join sync overhead (~61 ms added) far exceeds the parallel-computation saving on 12 cores. This matches
RESEARCH §Parallelism item 1 ("expected gain modest; sync overhead may eat it") and Pitfall 2. The cell
advance is cheap per cell (route-local walk), so the compute is too small to amortize thread creation.
 rayon was NOT adopted (D-15); a persistent thread pool would add sync complexity the phase forbids.

## Correctness / safety

- The inline parallel helper calls the SAME `Cell::advance` per cell (single source of truth — parity-safe);
  cells independent, segments shared immutable; std-only scoped threads, zero new unsafe, zero new deps.
- Safe-Rust grep: only `mobile.rs:19` + `lib.rs:63` (D-16 whitelist).
- `cargo test --locked --workspace` green (33 passed / 1 ignored); MODEL.md + model.rs byte-identical.
- Gates: fmt 0, clippy `-D warnings --all-targets` 0, test 0.

## Environment metadata (D-17)

- rustc/cargo 1.99.1 · Kernel 7.3.8-arch1-1 · 12 cores · 32,746,572 kB RAM
- Global rustflags: `-C target-cpu=native -C code-model=small` (recorded, not altered)
- HEAD: bench instrument 7a77a5c (single-thread baseline 97.628 ms) → parallel measurement on this HEAD.
- Caveat: CUDA inference engine contamination (~18 GB RSS); single-thread median 92.747 ms here vs the
  cpu_particles baseline 93.591 ms (same workload — deviation within run-to-run noise, noted honestly).
  The DECISION uses the SAME-bench single_thread vs parallel comparison (both measured in this window),
  not the cross-window cpu_particles baseline.

## Verdict

PERF-02 ✓ (D-12 resolved by measurement: honest documented negative result — both adopt-with-evidence and
negative-result satisfy the plan). SAFETY-01 ✓ (std-only, zero new unsafe/deps). VER-01 ✓ (gates green).
D-12 honored (measure-first; rejected on measured regression).
