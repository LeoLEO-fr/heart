# Phase 02 — Route-Storage Restructuring Metrics (plan 02-02)

Measured before/after for the run-table route-storage restructuring. All figures
captured in-session with adjacent before/after bench pairs; capture output under
gitignored `target/phase2-capture/`. Only transcribed numbers are committed.

## Premise failures + deviation (why the run-table, not the literal ~10 KB)

The original plan premise — "routes are 1,263 contiguous (base,len) spans -> ~10 KB"
— was **measurably FALSE** before any source edit (direct measurement of the live
`Blood::new` output). Two premise failures, resolved by orchestrator decision:

1. **Routes are fragmented, not contiguous.** The 757,685-entry route array is
   fragmented into **30,116 maximal-contiguous runs** (avg 25.2, min 5, max 489
   entries); only route 0 is single-run. Each of the 1,263 routes is a concatenation
   of 25-62 part ranges. A one-(base,len)-pair-per-route design would index WRONG
   geometry segments for ~all routes — a silent semantic regression (particles on
   wrong centrelines) that capture-parity (GPU-vs-CPU, both new encoding) and model
   physiology tests CANNOT catch. **The ~10 KB / 1,263-span target is unreachable
   without breaking circuit circulation. Option 3 (literal ~10 KB) REJECTED.**

2. **model.rs structural interface conflict.** `simulation/tests/model.rs` pins the
   internal route-slot representation in two STRUCTURAL tests
   (`shared_segments_preserve_every_route`, `every_vessel_has_a_guide`). Eliminating
   per-slot route storage breaks both. Resolved by **D-18**: the binding invariant is
   the physiology contract (5.04 L/min, 120/80 mmHg) + MODEL.md; the two structural
   tests pin the INTERNAL representation and were re-derived to pin the new run-table
   semantics (pinning new exact behavior, NOT weakening per D-05).

**Decision — Option 2/Option 1 (run-table, position-preserving).** A run-table of the
30,116 actual runs (240,928 B) + per-route sequencing `Vec<Route{first_run,run_count}>`
(1,263 x 8 B = 10,104 B) = **251,032 B** route storage delivers a real, arithmetically
verified **~91.7% route-storage reduction** AND preserves EXACT observable behavior
(the run-table reproduces the same fragmented geometry sequence -> identical particle
positions). Physiology assertions + MODEL.md stayed byte-identical throughout.

## Measured before/after (adjacent in-session bench pair)

| Metric | Before (96b4e60) | After (7d9f5ac) | Change |
| --- | --- | --- | --- |
| `storage_bytes` (deterministic) | 7,206,420 B | 4,426,712 B | -2,779,708 B (-38.6% total) |
| Route storage specifically | 3,030,740 B (757,685 u32) | 251,032 B (30,116 runs + 1,263 routes) | -2,779,708 B (**-91.7%**) |
| Geometry (unchanged) | 4,175,680 B (65,245 segs x 64 B) | 4,175,680 B | 0 |
| `blood_init` median latency | 6.0028 ms | 3.0155 ms | **-49.8%** |
| Peak RSS (VmHWM, approximate) | 17,056 kB | 16,056 kB | -1,000 kB |
| Resident sampler max (approximate) | 16,180 KiB | 16,144 KiB | -36 KiB |

`storage_bytes` is the deterministic, arithmetically-verified figure:
4,426,712 = 4,175,680 (geometry) + 240,928 (runs) + 10,104 (routes). The before figure
7,206,420 = 4,175,680 + 3,030,740 (per-entry routes). Both match the bench's printed
`Segment bytes` exactly.

**Latency note:** the ~50% `blood_init` drop is a real algorithmic effect — the old
code built a 757,685-entry route array (`routes.extend(range)` per part occurrence) and
used per-entry `segments[k]` indirection in the duration/seed walks; the new code builds
30,116 runs + 1,263 route records and indexes geometry directly. Measured as an adjacent
in-session pair to control for contamination drift; treat as directional given the
contaminated environment (see caveat below).

**RSS note:** VmHWM / resident-sampler are whole-process, approximate metrics in a
contaminated session and do not isolate the route-table change; the deterministic
storage reduction (-2.78 MB) is the authoritative memory figure (MEM-01/MEM-02).

## Gate outcomes (all passed — change KEPT, no revert)

- `cargo fmt --all --check` — OK
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean (no warnings/errors)
- `cargo test --locked --workspace` — all suites pass; physiology 5.04 L/min + 120/80 mmHg
  byte-identical; re-derived structural + tracer edge-case tests pass; constant-sync
  (`wgsl_matches_rust_constants`) passes with workgroup-64 / clamp / 137 / 0.68 /
  0.618034 / 38 / 26 literals intact
- Capture parity (`assert_parity`, tolerance 0.001, GPU-vs-CPU): **both** variants pass —
  `cargo test --locked capture -- --ignored --nocapture` (default 1408x940, RTX 3060
  Vulkan, 28.85 s) and `SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored`
  (960x660, 26.60 s). GPU instance centers + oxygen match CPU fallback within 0.001.

## Environment metadata (contamination caveat)

- rustc / cargo 1.99.1; edition 2024; `[profile.dev] debug=0`; Cargo.lock committed (`--locked` everywhere).
- Global rustflags (`~/.cargo/config.toml`): `-C target-cpu=native -C code-model=small`.
- Kernel 7.3.8-arch1-1; 12 cores; GPU NVIDIA GeForce RTX 3060 (Vulkan, driver 620.85.02).
- **Contamination:** load average 4.00 / 5.21 / 5.67 at bench time — a resident CUDA
  inference engine (~18 GB RSS) is active on the machine. Latency figures carry
  uncertainty; the adjacent before/after pair is the mitigation. Criterion `change:`
  lines compare against gitignored `target/criterion` baselines and are NOT authoritative.
- Capture tests overwrite shared PNGs under `target/`; run alone, never concurrent with
  benches or physics-changing edits.

## Commit chain

- `0f35158` docs(02-02): revise plan to run-table design + deviation note
- `7d9f5ac` feat(02-02): run-table route storage (atomic CPU blood.rs + GPU flow.wgsl +
  renderer.rs + re-derived model.rs/tracer.rs tests)