# 03-COMPARISON.md — Mission report table (Phase 3 / plan 03-01, Task 2)

**Sources (verbatim transcription ONLY — no re-measurement, no invented numbers):**
- Before: .planning/baselines/phase1-baseline.md §1-§5 (execution HEAD ff1059c)
- After: .planning/phases/02-aggressive-safe-optimization/02-METRICS-phase-gate.md §4-§5 (execution HEAD 5c8babb-era measurement window)
- No benches re-run in Phase 3: the Phase 2 measurement window stands (re-running would create a second, non-comparable window).

## 1. Runtime class (medians + printed CIs, as recorded)

| Bench target | Before (ff1059c) | Final (phase-gate) | Delta | Before CI → Final CI |
|---|---|---|---|---|
| blood_init/Blood::new | 5.7454 ms | 2.9995 ms | −47.8% | [5.7247, 5.7673] → [2.9916, 3.0082] |
| cpu_particles/600_frames | 93.591 ms | 91.926 ms | −1.8% | [93.139, 94.063] → [91.857, 92.003] |
| atlas_build | 2.7096 ms | 2.3642 ms | −12.7% | [2.7032, 2.7171] → [2.3627, 2.3657] |
| mesh_vessels (detail=true) | 27.891 ms | 27.237 ms | −2.3% | [27.846, 27.942] → [27.220, 27.256] |
| asset_decode/full_detail_heart | 17.993 ms (wave-3 before) | 2.0195 ms | −88.7% (≈8.8×) | [17.975, 18.011] → [2.0114, 2.0285] |
| parallel_advance/single_thread | 97.628 ms (wave-4 instrument) | 92.054 ms | −5.7% | — → [91.952, 92.159] |
| parallel_advance/parallel | — | 172.23 ms | REJECTED per D-12 | [171.90, 172.57] (negative result, documented) |

asset_decode and parallel_advance have no Phase-1 baseline (benches created in waves 3/4); their before-values
are the wave-3/wave-4 adjacent-pair befores recorded in 02-METRICS-memoization.md / 02-METRICS-parallel.md.

## 2. Throughput class (recomputable derivations, transcribed)

| Metric | Before | Final | Note |
|---|---|---|---|
| cpu_particles cell-advances/s | 85,553,098 (≈8.56×10⁷) | 87,106,920 | = (13,345 cells × 600 frames) / median s |
| blood_init segment bytes/s | 1,254,293,869 (≈1.25 GB/s) | 1,475,822,136 (≈1.48 GB/s) | input constant CHANGED by design: storage 7,206,420 → 4,426,712 B (−38.6%, run table). The HONEST comparison is the LATENCY delta (−47.8%), which outpaces the storage shrink (−38.6%) |

## 3. Peak RAM class (VmHWM per bench process, safe /proc/self/status parsing — D-04, zero unsafe)

| Bench process | Before (baseline §4) | Final (phase-gate §4) | Delta |
|---|---|---|---|
| blood_init | 19,848 kB | 13,196 kB | −6,652 kB |
| cpu_particles | 24,488 kB | 18,848 kB | −5,640 kB |
| atlas_build + mesh_vessels | 74,908 kB | 73,124 kB | −1,784 kB |
| asset_decode | (bench did not exist at baseline) | 99,544 kB | +35,644 kB — honest memoization cost (cache holds decoded GLB/JPEG pixels; wave 3 traded memory for −88.7% decode latency) |

Resident sampler maxima (statm, baseline §4): 18,156 / 24,684 / 75,044 KiB before; phase-gate prints
13,196 / 19,096 / 73,348 / 18,864 / 99,544-side figures per target — consistent with the VmHWM table.

## 4. Allocations class (MEM-01 limitation — carried VERBATIM)

Exact allocation counts/bytes are UN-TOOLABLE safely: implementing a counting GlobalAlloc requires
unsafe impl, forbidden by the safe-Rust mission rule (counting method REJECTED per D-08 — baseline §5).
The recorded proxies (phase-gate §4 / baseline §5) are:
- storage_bytes: 7,206,420 → 4,426,712 B (−38.6%); route storage 3,030,740 → 251,032 B (−91.7%, wave 2)
- vertex capacity: −457,320 vertices (~−29 MB, zero reallocs, wave 1)
- Peak RSS deltas per bench process (§3 above)
No allocation counts were invented; the limitation is stated wherever allocation claims appear.

## 5. Caveats that MUST accompany this table

(a) CONTAMINATION: a resident CUDA inference engine (~18 GB RSS, fluctuating load) was present during both
measurement windows. Baseline-vs-final mixes windows; deltas are measured-at-recorded-HEAD numbers, not
guaranteed exact. Adjacent in-session pairs (wave 2/3/4 befores) are the strongest comparisons.
(b) GLOBAL RUSTFLAGS (D-17): -C target-cpu=native -C code-model=small from ~/.cargo/config.toml — recorded,
NOT altered. Comparisons are valid only while these persist; target-cpu=native implies the binary is tuned
for THIS machine's CPU (portability implication acknowledged in 02-METRICS-release.md).
(c) MEASUREMENT CONFIG: Criterion 0.8.2 defaults (100 samples, 3 s warm-up, 5 s target); workload constants
unchanged (600 frames, dt=1/60, 13,345 cells) across all runs (D-02 comparability).

## 6. Environment metadata block (phase1-baseline §1 format)

| Item | Value |
|---|---|
| rustc / cargo | 1.99.1 |
| Kernel | 7.3.8-arch1-1 |
| CPU cores | 12 |
| RAM (MemTotal) | 32,746,572 kB (~31.2 GiB) |
| GPU | NVIDIA GeForce RTX 3060, driver 620.85.02, Vulkan ICD present |
| Build profile | release; FINAL [profile.release] = strip = true only (wave 5, D-14); baseline was stock, not stripped |
| Binary size | baseline 79,855,568 B (not stripped) → final dual-reported: 74,670,456 B stripped / 79,892,936 B unstripped (02-METRICS-release.md) |
| Clean-build wall time | baseline 60.55 s; final levers measured per-lever (02-METRICS-release.md: strip 67.74 s; thin LTO 85.32 s; fat LTO 140.58 s; CGU=1 57.80 s — all codegen levers rejected) |
| Cargo.lock | committed; --locked green on every command; Phase-2 change = +1 line (app-side criterion dev-dep, no new packages) |
| Global rustflags | -C target-cpu=native -C code-model=small — recorded, NOT altered |
| Measurement HEADs | baseline ff1059c; phase-gate 5c8babb-era; Phase 3 execution HEAD recorded in 03-DIFF-REVIEW.md (17e5b42) |

## Verdict

Success criterion 2 TRUE: the report table is filled with ONLY actually measured values, transcribed verbatim
from the two committed Phase 1/2 docs; all four classes (Runtime / Throughput / Peak RAM / Allocations) present;
MEM-01 limitation, contamination caveat, and rustflags caveat carried; environment block in baseline format.