# 02-METRICS-phase-gate.md — Phase-end gate suite + six-target measured comparison (Wave 5 / plan 02-05)

**Phase:** 02-aggressive-safe-optimization · **Date:** 2026-12-16 · **Requirements:** VER-01, D-02, D-03, D-17
**Execution HEAD:** 5c8babb (recorded before the suite; branch main; all commits LOCAL — no remote push)
**This document is the Phase 3 report-table input** (Runtime / Throughput / Peak RAM / Allocations, measured values only).

## 1. Gate results (VER-01, at HEAD 5c8babb)

| Gate | Command | Exit | Note |
|---|---|---|---|
| fmt | cargo fmt --all --check | 0 | clean |
| clippy | cargo clippy --locked --workspace --all-targets -- -D warnings | 0 | zero warnings |
| test | cargo test --locked --workspace | 0 | 33 passed / 0 failed / 1 ignored (baseline was 28 passed; +5 from 02-01-3 tracer drift tests) |

Test summary detail (per-suite lines from the run): 1 + 8 + 1 + 10 (1 ignored = the #[ignore] Vulkan capture test) + 0 + 1 + 7 + 5 = 33 passed, 1 ignored. Model assertions intact: 5.04 L/min output and 120/80 mmHg tests unchanged (D-03).

## 2. Physiology contract check (D-03 / D-18)

- MODEL.md: git diff ff1059c..HEAD -- MODEL.md is EMPTY — byte-identical since the Phase 1 baseline HEAD. ✓
- simulation/tests/model.rs: the diff is NOT empty — 3 hunks touching exactly the two STRUCTURAL interface tests
  named by D-18 (shared_segments_preserve_every_route, every_vessel_has_a_guide_on_a_closed_particle_route).
  These were re-derived in wave 2 (02-02) when the run-table optimization changed the pinned internal
  route-slot representation — D-18 (locked at the wave-2 checkpoint, recorded in 02-CONTEXT.md) permits this
  as PINNING, not weakening: the physiology assertions (units_and_calibration, valves, tracers, ecg) and
  MODEL.md remain byte-identical throughout.
- DEVIATION note (honest): the plan's literal wording 'diff must be EMPTY' predates D-18 (plan committed
  a1d2f58, D-18 added at the wave-2 checkpoint). The D-18 refinement governs: physiology contract intact,
  structural pinning re-derived with justification. The re-derivation is documented in 02-02-SUMMARY.md.
- simulation/examples/performance.rs: untouched (no group changed it).

## 3. Safety grep (SAFETY-01, D-16) — actual output pasted verbatim

    grep -rn 'unsafe' --include='*.rs' app anatomy simulation

    app/src/ui/mobile.rs:19:    let view = unsafe { window.ui_view.cast::<objc2_ui_kit::UIView>().as_ref() };
    app/src/lib.rs:63:#[unsafe(no_mangle)]

Output contains ONLY the two whitelisted pre-existing sites (parallel-session-owned platform boundary code).
Zero new unsafe introduced by any wave 1-5 commit. (A wave-4 bench doc-comment containing the prose word
'unsafe' was reworded at 5c8babb so the grep output is literally whitelist-only.)

## 4. Full statistical bench runs — six targets (Criterion defaults, sequential, isolated)

Command per target: cargo bench --workspace --locked --bench <name>. Stdout captured verbatim under the
gitignored target/phase2-capture/ (blood_init.txt, cpu_particles.txt, atlas_build.txt, parallel_advance.txt,
asset_decode.txt). mesh_vessels is a bench FUNCTION inside the atlas_build target (no separate binary).
Runs are sequential, one process at a time, no concurrent heavy work (D-08 measurement isolation).

### Medians + confidence intervals as printed (transcribed verbatim)

| Bench function | Median | CI (as printed) | Printed constants | Peak RSS (VmHWM) |
|---|---|---|---|---|
| blood_init/Blood::new | 2.9995 ms | [2.9916, 3.0082] | Segment bytes: 4426712 | 13,196 kB |
| cpu_particles/600_frames | 91.926 ms | [91.857, 92.003] | Cells: 13345 | 18,848 kB |
| atlas_build | 2.3642 ms | [2.3627, 2.3657] | — | 73,124 kB (process hosts atlas_build + mesh_vessels) |
| mesh_vessels (detail=true) | 27.237 ms | [27.220, 27.256] | — | (same process as above) |
| parallel_advance/single_thread | 92.054 ms | [91.952, 92.159] | Cells: 13345 | 18,560 kB |
| parallel_advance/parallel | 172.23 ms | [171.90, 172.57] | (REJECTED per D-12 — kept as instrument only) | — |
| asset_decode/full_detail_heart | 2.0195 ms | [2.0114, 2.0285] | — | 99,544 kB |

### Latency comparison vs Phase 1 baseline (ff1059c) and group befores — ONLY measured values

| Target | Before | Final | Delta | Before source |
|---|---|---|---|---|
| blood_init | 5.7454 ms | 2.9995 ms | −47.8% | Phase 1 baseline §2 |
| cpu_particles | 93.591 ms | 91.926 ms | −1.8% | Phase 1 baseline §2 |
| atlas_build | 2.7096 ms | 2.3642 ms | −12.7% | Phase 1 baseline §2 |
| mesh_vessels | 27.891 ms | 27.237 ms | −2.3% | Phase 1 baseline §2 |
| asset_decode | 17.993 ms | 2.0195 ms | −88.7% | wave-3 BEFORE (02-METRICS-memoization.md) |
| parallel_advance (single) | 97.628 ms | 92.054 ms | −5.7% | wave-4 Task-1 instrument baseline (02-METRICS-parallel.md) |

### Derived throughput (arithmetic from printed constants — recomputable, mirroring baseline §3)

- cpu_particles throughput = (Cells × 600 frames) / median seconds = 8,007,000 / 0.091926 ≈ 87,106,920
  cell-advances/s (baseline: 85,553,098 ≈ 8.56×10⁷) → +1.8% throughput
- blood_init throughput = Segment bytes / median seconds = 4,426,712 / 0.0029995 ≈ 1,475,822,136 B/s
  (~1.48 GB/s). NOTE: the input constant CHANGED by design — route storage shrank 7,206,420 → 4,426,712 B
  (−38.6%, wave-2 run table). Baseline throughput was 7,206,420 / 0.0057454 ≈ 1.25 GB/s. The latency drop
  (−47.8%) outpaces the storage shrink (−38.6%), so bytes-constructed-per-second still rises; the honest
  comparison is the LATENCY delta, with the storage delta reported separately.

### Peak RSS comparison (MEM-02, VmHWM per bench process)

| Bench process | Phase 1 baseline | Final | Delta |
|---|---|---|---|
| blood_init | 19,848 kB | 13,196 kB | −6,652 kB |
| cpu_particles | 24,488 kB | 18,848 kB | −5,640 kB |
| atlas_build + mesh_vessels | 74,908 kB | 73,124 kB | −1,784 kB |
| asset_decode | (bench did not exist at baseline) | 99,544 kB | +35,644 kB honest memoization cost (wave 3: cache holds decoded GLB/JPEG pixels) |

Caveat (honest): RSS figures come from a machine with a resident CUDA inference engine (~18 GB RSS, fluctuating
load). The blood_init/cpu_particles drops are consistent with the measured storage reductions (wave-1 vertex
capacity −457,320 verts ≈ −29 MB at build; wave-2 route storage −91.7%), but per-process VmHWM varies
run-to-run; treat the deltas as measured-at-this-HEAD, not guaranteed exact.

### Allocations class (MEM-01 limitation note)

Exact allocation counts/bytes are UN-TOOLABLE safely: implementing a counting GlobalAlloc requires
unsafe impl, forbidden by the safe-Rust mission rule (D-08 rejected it). The recorded proxies are:
- storage_bytes: 7,206,420 → 4,426,712 B (−38.6%, wave-2 run table; route storage −91.7%: 3,030,740 → 251,032 B)
- vertex capacity: −457,320 vertices (~−29 MB, zero reallocs, wave 1)
- Peak RSS deltas per bench process (table above)
This limitation is stated in every Phase 2 metrics doc and must carry into the Phase 3 report table.

## 5. Environment metadata block (D-17)

| Item | Value |
|---|---|
| rustc / cargo | 1.99.1 |
| Kernel | 7.3.8-arch1-1 · 12 cores · 32,746,572 kB RAM |
| GPU | NVIDIA RTX 3060 (Vulkan ICD present; capture tests not re-run at phase end — parity was gated in wave 2) |
| Global rustflags (~/.cargo/config.toml) | -C target-cpu=native -C code-model=small — recorded, NOT altered |
| Build profile | release with [profile.release] strip = true (wave 5, D-14); no LTO/CGU overrides (all rejected by measurement) |
| git HEAD | 5c8babb (branch main; LOCAL commits only — no remote push) |
| Cargo.lock | committed; --locked green on every command; only Phase-2 change = +1 line (app-side criterion dev-dep ref, wave 3, no new packages) |
| Bench config | Criterion 0.8.2 defaults: 100 samples, 3 s warm-up, 5 s measurement target; workload constants unchanged (600 frames, dt=1/60, 13,345 cells) |

Contamination caveat: same resident CUDA engine as the baseline window; before/after comparisons use
adjacent in-session pairs where possible, and the baseline-vs-final table above mixes windows — deltas are
measured numbers with the stated noise caveat, never invented baselines.

## 6. Verdict

VER-01 ✓: all three gates green at phase end (exit codes recorded); six-target measured comparison table
with recomputable throughput and Peak RSS figures; env metadata incl. rustflags + HEAD + Cargo.lock state.
D-03 ✓ (as refined by D-18): MODEL.md byte-identical; physiology assertions untouched; the two structural
interface tests re-derived with recorded justification (wave-2 checkpoint decision).
SAFETY-01 ✓: safety grep output pasted; only the two whitelisted sites.
D-02 ✓: full statistical Criterion runs, sequential/isolated, stdout captured verbatim under target/.
Phase 2 ends ready for gsd-verifier goal-backward verification and the Phase 3 report.