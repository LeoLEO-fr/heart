# Phase 1 Baseline — Pulse Atlas Measurement Record

**Canonical baseline artifact (D-09).** Criterion results live in gitignored `target/criterion/`; this committed document is the authoritative record. Scratch stdout captures for this run are under `target/baseline-capture/` (gitignored): `build-time.txt`, `binary-size.txt`, `env-metadata.txt`, `bench-full.txt`. Every number below is transcribed verbatim from those captures — nothing invented (T-2-01 mitigation).

## 1. Environment metadata block (D-05)

| Item | Value |
|------|-------|
| rustc | 1.99.1 (58cf8f9c3 2026-10-13), commit-hash `58cf8f9c35b355199727627d07ae34a4e2846d67` |
| LLVM | 23.1.1 |
| cargo | 1.99.1 (5f94df478 2026-08-27) |
| Target triple (rustc host) | `x86_64-unknown-linux-gnu` |
| Kernel | `7.3.8-arch1-1` |
| CPU cores | 12 |
| RAM (MemTotal) | 32,746,572 kB (~31.2 GiB) |
| GPU | NVIDIA GeForce RTX 3060 (GA106), driver 620.85.02, 12,288 MiB; Vulkan ICD `nvidia_icd.json` present |
| Build profile | release, **stock** — no `[profile.release]` LTO / codegen-units override at baseline time |
| Benchmark config | Criterion 0.8.2 defaults: 100 samples, 3 s warm-up, 5 s measurement target. Workload constants: 600 frames, dt = 1/60 s. `realistic_vessels` NOT timed (suite kept small per 01-01). |
| Measurement date | 2026-12-15T22:59:55Z (UTC) / 2026-12-16 01:59 MSK (local) |
| git HEAD | `ff1059c` (full `ff1059cc97522b6e3a7a290521f044c985ac8b77`), branch `main` — AUTHORITATIVE execution-time HEAD (pitfall 7; supersedes planning-time snapshots e1947f0 / f1a7223) |
| Cargo.lock | committed (`git ls-files Cargo.lock`), contains `name = "criterion"` version 0.8.2 |

## 2. Benchmark latency table (full statistical run, Criterion defaults)

Criterion prints `[CI_lower, median, CI_upper]`; the **median** is the middle value. These are the canonical Phase 1 baseline latencies.

| Bench function | Crate | Median latency | Confidence interval (as printed) |
|----------------|-------|---------------|----------------------------------|
| `blood_init/Blood::new` | simulation | **5.7454 ms** | [5.7247 ms, 5.7673 ms] |
| `cpu_particles/600_frames` | simulation | **93.591 ms** | [93.139 ms, 94.063 ms] |
| `atlas_build` | anatomy | **2.7096 ms** | [2.7032 ms, 2.7171 ms] |
| `mesh_vessels` (detail=true) | anatomy | **27.891 ms** | [27.846 ms, 27.942 ms] |

Both simulation AND anatomy crates are represented in the run (pitfall 1 check passed). The `change` / `Found N outliers` lines in `bench-full.txt` are Criterion's comparison against its stored prior baseline (the `--sample-size 10` smoke run in `target/criterion/`) and are **not** baseline metrics — the absolute medians above are the record.

## 3. Derived throughput (arithmetic from printed constants — recomputable)

Workload constants printed by the benches: `Segment bytes: 7206420`, `Cells: 13345`.

- **cpu_particles throughput** = (Cells × 600 frames) / cpu_particles median seconds
  = (13,345 × 600) / 0.093591 s = 8,007,000 / 0.093591 ≈ **85,553,098 cell-advances / second** (~8.56 × 10⁷)
- **blood_init throughput** = (Segment bytes) / blood_init median seconds
  = 7,206,420 / 0.0057454 s ≈ **1,254,293,869 bytes / second** (~1.25 × 10⁹, ≈1.25 GB/s of segment data constructed)

Inputs shown so Phase 2 recomputation is verifiable (T-2-01 mitigation).

## 4. Peak RSS (VmHWM) per bench workload (MEM-02)

Parsed safely from `/proc/self/status` `VmHWM` (D-04; zero unsafe). Each Criterion bench target runs as its own process, so each figure is a clean per-process high-water mark (pitfall 4).

| Bench target (process) | Peak RSS (VmHWM) | Resident sampler max (/proc/self/statm) |
|------------------------|------------------|------------------------------------------|
| `blood_init` | **19,848 kB** | 18,156 KiB |
| `cpu_particles` | **24,488 kB** | 24,684 KiB |
| `atlas_build` + `mesh_vessels` (shared anatomy process) | **74,908 kB** | 75,044 KiB |

Note: the anatomy bench binary hosts BOTH `atlas_build` and `mesh_vessels` in one process, so its VmHWM (74,908 kB) is the peak across both workloads. These figures include Criterion's own minimal-feature runtime noise, which is constant across before/after runs, so Phase 2 comparisons stay valid (RESEARCH pitfall note).

## 5. Allocation / memory approximation

- Resident-memory approximation comes from the safe `/proc/self/statm` sampler thread (figures above).
- The counting-`GlobalAlloc` method was **REJECTED per D-08** — implementing that trait requires `unsafe impl`, which the safe-Rust mission rule forbids. Zero `unsafe` anywhere in bench code.
- Exact allocation counts / allocation bytes are **deferred to Phase 2 tooling (MEM-01)**; this baseline records resident-memory approximation only.

## 6. Build time & binary size

- **Clean-build wall time:** **60.55 s** (60,550 ms), `cargo build --workspace --release --locked` exit 0. Fully clean — `cargo clean` first removed 23,257 files / 18.5 GiB, so this is a from-scratch build, not incremental. CI build times (Swatinem/rust-cache) are NOT comparable; local clean-build number only.
- **Binary size:** **79,855,568 bytes** (76.15 MiB) for `target/release/pulse-atlas`.
- **Strip state:** `file` reports `not stripped` (symbols present) — recorded from actual output, not assumed (RESEARCH assumption A6).
- **GLB-asset dominance caveat:** binary size is dominated by embedded GLB assets (`include_bytes!` in `app/src/exterior.rs`). Phase 2 size deltas must be interpreted against this ~76 MiB baseline, where code/data changes are a small fraction.

## 7. Gate results (VER-01, on execution-time HEAD `ff1059c`)

| Gate | Command | Exit | Note |
|------|---------|------|------|
| fmt | `cargo fmt --all --check` | **0** | clean |
| clippy | `cargo clippy --locked --workspace --all-targets -- -D warnings` | **0** | 0.3 s incremental, zero warnings |
| test | `cargo test --locked --workspace` | **0** | **28 passed / 0 failed / 1 ignored** (the `#[ignore]` Vulkan capture test) |

Gates re-run fresh on the execution-time HEAD rather than trusting the stale e1947f0 record (pitfall 7 / T-2-02 mitigation). The `#[ignore]` capture tests were NOT run in this phase (they need a Vulkan ICD and overwrite shared PNGs; they are a Phase 2 gate per ROADMAP success criterion 4).

## 8. Reproducibility protocol

- Runs executed **sequentially and isolated** — no concurrent heavy work, no capture tests during bench runs (D-05 / pitfall 5 / T-2-03 mitigation).
- `--locked` passed on every cargo command (Cargo.lock committed).
- `target/criterion/` is gitignored, so this committed document is the record (D-09).
- CI does not run benches (D-10); local smoke + full runs only.
- Physiology contract untouched (D-07): `MODEL.md` and `simulation/tests/model.rs` byte-identical to the committed version (5.04 L/min, 120/80 mmHg) — `git diff HEAD` empty for both.

---
*Baseline measured at HEAD `ff1059c` on 2026-12-15T22:59:55Z (UTC). Ready for Phase 2 before/after comparison.*