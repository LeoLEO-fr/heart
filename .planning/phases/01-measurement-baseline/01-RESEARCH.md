# Phase 1: Measurement Baseline - Research

**Researched:** 2026-12-16
**Domain:** Rust benchmarking (Criterion.rs), safe-Rust memory measurement, reproducible build metrics in a cargo workspace
**Confidence:** HIGH (crates.io API + official criterion repo + codebase verified this session)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

- **D-01:** Build on the existing `simulation/examples/performance.rs` harness rather than replacing it. Whether to add Criterion (dev-dependency) or extend the existing harness is decided by research. Any new dependency must be justified in writing (DEP rule).
- **D-02:** Benchmarks must cover the hot paths named in CONCERNS.md: simulation integration (`simulation/src/blood.rs`), anatomy graph/mesh construction, and the CPU particle update path.
- **D-03:** Baseline metrics to record: (a) benchmark latency/throughput per hot path, (b) release binary size of `pulse-atlas`, (c) clean workspace build time, (d) peak resident memory of benchmark runs.
- **D-04:** Peak RSS must be measured with safe Rust only — e.g., parsing `/proc/self/status` (`VmHWM`) — no FFI, no unsafe.
- **D-05:** Environment metadata recorded alongside numbers: rustc/cargo version, kernel, core count, RAM, GPU (RTX 3060 via Vulkan ICD), build profile, benchmark configuration. Reproducibility: fixed workload parameters; never run two heavy benchmarks concurrently.
- **D-06:** fmt/clippy/test gates must be green on HEAD before any optimization commits (recorded in STATE.md at HEAD e1947f0). Benchmark harness code itself must pass the same gates (`--workspace`, `--locked`).
- **D-07:** The physiology contract is untouched: MODEL.md formulas and `simulation/tests/model.rs` expectations (5.04 L/min, 120/80 mmHg) must remain exactly as-is.

### the agent's Discretion

- Exact benchmark suite composition, Criterion vs hand-rolled harness choice, and measurement tooling details are at the agent's discretion, subject to D-01–D-07.

### Deferred Ideas (OUT OF SCOPE)

- Actual optimizations (allocation reduction, hot-path rewrites, WGSL kernel changes, release-profile tuning, dependency audit) — all Phase 2 scope.
- Creative experimentation — Phase 4, on `experiment/creative-evolution` branch only.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PERF-01 | Criterion benchmark baseline recorded for simulation and anatomy hot paths (latency, throughput), with environment metadata | Criterion 0.8.2 as dev-dependency in `simulation` + `anatomy` benches (`benches/` + `[[bench]] harness = false`); env-metadata protocol below; throughput derived from fixed workloads (600 CPU frames, Blood::new median) |
| MEM-02 | Peak resident memory measured for benchmark workloads and reduced where justified | Safe `/proc/self/status` VmHWM parser per bench-target process (D-04); reduction is Phase 2 — Phase 1 only measures |
| VER-01 | fmt/clippy/test gates green after each change group | AGENTS.md gates re-run on current HEAD (gates recorded at e1947f0; HEAD is now f1a7223 with docs-only commits — re-verify at execution); bench code must pass `clippy --all-targets -D warnings` |
</phase_requirements>

## Summary

Phase 1 is a measurement-only phase: no production code changes, no physiology changes, no optimizations. The deliverable is a benchmark harness plus recorded, reproducible baseline numbers (latency/throughput, binary size, build time, peak RSS, allocations) so Phase 2's before/after claims are verifiable.

**Verified stack recommendation:** add Criterion.rs **0.8.2** as a *dev-dependency* to `simulation` and `anatomy` with `default-features = false, features = ["cargo_bench_support"]`. Verified this session via the crates.io API (created 2017-12-02, 377.5M total downloads, 95.6M recent, MSRV rust 1.86, not yanked) and the official repo (github.com/criterion-rs/criterion.rs, default branch `master`, last pushed 2026-12-07). slopcheck rated it **[OK]**. Local toolchain is rustc/cargo 1.99.1 — well above Criterion's MSRV. [VERIFIED: crates.io API + github.com/criterion-rs/criterion.rs Cargo.toml]

**Key gaps in the existing harness:** `simulation/examples/performance.rs` measures only two things — median `Blood::new` init time (9 iterations) and wall time of 600 CPU frames over all cells — and prints segment bytes plus a state hash. It produces **no statistics/confidence intervals, no throughput figures, no peak RAM, no allocation counts, no environment metadata**, and it is not wired into `cargo bench`. Since PERF-01 explicitly names Criterion, the resolution of D-01's open question is: **keep the example as a fast manual sanity tool, and add Criterion bench targets alongside it** (simulation benches in `simulation/benches/`, anatomy benches in `anatomy/benches/`).

**Measurement mechanics, all safe Rust:** peak RSS via parsing `/proc/self/status` `VmHWM` (one bench target = one process = one clean high-water mark); allocation counts/bytes via a small hand-rolled counting `GlobalAlloc` wrapper *inside the bench binaries only* (gated by an atomic flag so Criterion's own allocations are not counted); build time via `cargo clean` + wall-clock `cargo build --workspace --release --locked`; binary size via `stat -c %s target/release/pulse-atlas` (currently 79,549,944 B ≈ 75.9 MiB, dominated by embedded GLB assets via `include_bytes!`).

**Primary recommendation:** Criterion 0.8.2 (minimal features) as dev-dep in simulation+anatomy, three bench targets (blood init, CPU particle advance, anatomy build), VmHWM + counting-allocator helpers in each bench binary, baseline numbers committed to `.planning/baselines/` with a fixed environment metadata block.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Simulation integration benchmark (Blood::new, Sim::tick + Cell::advance) | `simulation` crate benches | — | Hot paths live in `simulation/src/blood.rs`; bench target belongs to the crate that owns the code |
| Anatomy graph/mesh construction benchmark (Atlas::build, Mesh builders) | `anatomy` crate benches | — | Same ownership rule; `anatomy` depends only on glam/bytemuck |
| Peak RSS measurement | bench binaries (parse `/proc/self/status`) | — | Process-local, safe std-only; no FFI per D-04 |
| Allocation counting | bench binaries (counting `GlobalAlloc`) | — | Bench-only concern; never touches production code |
| Release binary size / build time | workspace-root measurement protocol | — | `pulse-atlas` bin lives in `app`; measured from workspace root with `--workspace --release` |
| Baseline artifact recording | `.planning/baselines/` (committed docs) | — | `commit_docs: true`; Criterion raw output lives in gitignored `target/criterion/` and must be transcribed |
| Gate verification (fmt/clippy/test) | workspace root commands | CI (`.github/workflows/ci.yml`) | AGENTS.md commands; CI already runs the same three gates |

## Project Constraints (from AGENTS.md)

- Safe Rust only: no `unsafe`, no FFI, no inline assembly in changed code (mission hard rule; SAFETY-01).
- Cargo.lock is committed — every cargo invocation uses `--locked`; adding Criterion **changes Cargo.lock, which must be committed**.
- `default-members = ["app"]` — bare `cargo build/test/bench` only touches `app`; always pass `--workspace` or `-p <crate>`.
- Verification gates (from workspace root): `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`.
- Capture tests are `#[ignore]`, need a Vulkan ICD, overwrite shared PNGs under `target/` — run sequentially, never concurrently with physics edits or heavy benchmarks (D-05).
- MODEL.md physiology contract (5.04 L/min, 120/80 mmHg asserted in `simulation/tests/model.rs`) must not change in this phase (D-07).
- Edition 2024, resolver 3, `[profile.dev] debug=0`.
- No project skill directories exist (`.claude/skills`, `.agents/skills` — verified absent this session), so no skill patterns to account for.

## Standard Stack

### Core

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| criterion | 0.8.2 | Statistics-driven microbenchmarks, regression detection, CLI flags | The de-facto Rust benchmarking standard; PERF-01 names it explicitly. Verified: crates.io 0.8.2 (2026-02-04), repo active (pushed 2026-12-07), MSRV 1.86 ≤ local rustc 1.99.1. [VERIFIED: crates.io API + github.com/criterion-rs/criterion.rs] |
| std `hint::black_box`, `time::Instant` | std | Workload opacity + wall timing (already used by the existing example) | No dependency needed; the existing harness already uses both |
| `/proc/self/status` (`VmHWM`) via std `fs` | std | Peak RSS, safe-Rust only (D-04) | Linux kernel interface, plain text parse; no FFI. Semantics per Linux `proc(5)` man page [ASSUMED — standard kernel knowledge, not re-verified this session] |
| Hand-rolled counting `GlobalAlloc` | std | Allocation counts/bytes for MEM-01/MEM-02producibility (~40 safe lines, bench-binary only) | Zero deps, fully safe, mission-aligned; alternatives evaluated below |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| (none required) | — | — | gnuplot/cargo-criterion are NOT needed once `plotters`/`html_reports` are disabled; gnuplot is in fact absent on this machine (verified) |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Criterion | Extend `performance.rs` only | Rejected: PERF-01 names Criterion; hand-rolled stats (mean/median of N runs) lack outlier detection, confidence intervals, and comparison storage that Phase 2's before/after claims need |
| Criterion default features | `default-features = false, features = ["cargo_bench_support"]` | **Recommended.** Default features pull `rayon`, `plotters`, `alloca` (verified from official Cargo.toml). Plotting needs gnuplot (absent here) and `plotters` is a heavy dep chain; `cargo_bench_support` is required for plain `cargo bench` to work. Minimal justified footprint for the DEP rule |
| Counting GlobalAlloc | `dhat` crate 0.3.3 | Rejected: last release 2024-02-04 (≈2.5 years stale as of 2026-12), adds a dep, and its internal safety was not verified this session [ASSUMED]. A 40-line safe wrapper is simpler and dependency-free |
| Counting GlobalAlloc | jemalloc stats (`MALLOC_CONF`) | Rejected: heavy native dep + env plumbing; overkill for counts/bytes |
| VmHWM parse | `getrusage`/libc, `/usr/bin/time -v` | Rejected/kept as fallback: getrusage is FFI (forbidden by D-04); `/usr/bin/time -v` works but is an external wrapper less scriptable than in-process printing |

**Installation (dev-dependencies only — production deps untouched):**

```toml
# simulation/Cargo.toml
[dev-dependencies]
criterion = { version = "0.8", default-features = false, features = ["cargo_bench_support"] }

[[bench]]
name = "blood_init"
harness = false

[[bench]]
name = "cpu_particles"
harness = false
```

```toml
# anatomy/Cargo.toml
[dev-dependencies]
criterion = { version = "0.8", default-features = false, features = ["cargo_bench_support"] }

[[bench]]
name = "atlas_build"
harness = false
```

Run: `cargo bench --workspace --locked` (or `-p simulation` / `-p anatomy`). Adding criterion updates Cargo.lock — commit it, keep `--locked` everywhere.

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | slopcheck | Disposition |
|---------|----------|-----|-----------|-------------|-----------|-------------|
| criterion | crates.io | ~9 yrs (created 2017-12-02) | 377.5M total / 95.6M recent | github.com/criterion-rs/criterion.rs (active, pushed 2026-12-07) | [OK] | **Approved** [VERIFIED: crates.io API + official repo + slopcheck run] |
| dhat | crates.io | 0.3.3 released 2024-02-04 (stale) | not fetched | exists but maintenance-stale | not run (rejected before install) | **REJECTED** — do not use; hand-rolled wrapper instead |

**Packages removed due to slopcheck [SLOP] verdict:** none.
**Packages flagged as suspicious [SUS]:** none.

Note: slopcheck's `install` subcommand ran `cargo add criterion` in the repo during verification; the resulting `app/Cargo.toml` modification was reverted (`git checkout -- app/Cargo.toml`, tree verified clean). No dependency was actually added by research.

## Architecture Patterns

### Recommended Project Structure

```
simulation/
├── benches/
│   ├── blood_init.rs      # Criterion: Blood::new(&atlas) median (existing 9-iter workload)
│   ├── cpu_particles.rs   # Criterion: 600 CPU frames over all cells (Cell::advance path)
│   └── common.rs          # shared helpers: VmHWM parse, counting allocator, workload constants
├── examples/
│   └── performance.rs     # KEEP as-is (fast manual sanity tool; D-01 says build on, not replace)
anatomy/
└── benches/
    └── atlas_build.rs     # Criterion: Atlas::build() + mesh construction hot path
.planning/
└── baselines/
    └── phase1-<date>.md   # committed baseline table + environment metadata
```

Bench targets are wired per-crate (`[[bench]]` + `harness = false` in each crate's Cargo.toml) — this is the standard cargo layout and works with `default-members = ["app"]` as long as commands pass `--workspace` or `-p`. [VERIFIED: criterion README quickstart + workspace Cargo.toml inspected]

### Pattern 1: Criterion bench target (workspace-safe)

**What:** one `benches/<name>.rs` per hot path, `harness = false`, run via `cargo bench`.
**When to use:** every hot path in D-02.
**Example (from official criterion README):**

```rust
use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};

fn criterion_benchmark(c: &mut Criterion) {
    let atlas = anatomy::Atlas::build();          // fixture built once outside the timed region
    c.bench_function("blood_init", |b| {
        b.iter(|| black_box(simulation::blood::Blood::new(&atlas)));
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

Source: github.com/criterion-rs/criterion.rs README (fetched this session). [VERIFIED]

**Throughput derivation (mission table needs Throughput, not just latency):** compute from the fixed workload — e.g. `cells.len() / elapsed` for the 600-frame loop (cells advanced per second), `segments.storage_bytes() / elapsed` for Blood::new (bytes constructed per second). Criterion's `Throughput` fn type exists [ASSUMED — from training, not verified this session]; deriving throughput from the timed iteration count is equally valid and dependency-free.

### Pattern 2: Peak RSS via VmHWM (safe, per-process)

**What:** read `/proc/self/status`, parse the `VmHWM:` line (kB), print it at bench end.
**Why per-process:** `VmHWM` is the cumulative high-water mark since process start. `cargo bench` runs **each bench target binary as its own process** [ASSUMED — standard cargo behavior, high confidence], so per-bench-target isolation gives a clean per-workload RSS. Do NOT expect per-bench-function isolation inside one binary.
**Pitfalls:** format is `VmHWM:\t   12345 kB` (tab-separated, variable whitespace) — trim and split, ignore unparsable lines rather than panicking; Linux-only (Android port exists but benches are host-side; print `N/A` gracefully on non-Linux rather than failing); the value includes Criterion's own runtime allocations — with minimal features disabled, that noise is small and constant across before/after runs, so comparisons remain valid.

### Pattern 3: Counting allocator gated to workload windows — SUPERSEDED by D-08

> **SUPERSEDED by locked D-08:** the safe-Rust rule binds bench binaries too, and `GlobalAlloc`'s trait requires `unsafe impl`, so this pattern is rejected. Use the safe `/proc/self/statm` sampling fallback instead (Pattern 2 + per-task bench helpers). Kept here only as the rejected-alternative record for the DEP/SAFETY audit trail.

**What:** a `#[global_allocator]` wrapper around `System` with two `AtomicUsize` counters (bytes, count), enabled only around the timed workload via a second atomic flag.
**Why gated:** uncounted Criterion internals would otherwise dominate the numbers; gating keeps counts attributable to the workload.
**Pitfalls:** `dealloc` must take the size from the `Layout` passed by the allocator trait (safe API gives it — no unsafe needed); counts include the workload's transient allocations only while enabled; atomic increment overhead per alloc/dealloc is negligible relative to these workloads but should be acknowledged in the baseline doc.
**Scope:** lives in bench binaries only (`benches/common.rs`), never in `simulation/src` or `anatomy/src` — production code stays untouched (phase boundary).

### Anti-Patterns to Avoid

- **Bare `cargo bench` / `cargo test` without `--workspace`:** with `default-members = ["app"]` these silently skip simulation/anatomy benches. Always `--workspace` or `-p`.
- **Letting bench code fail clippy:** `cargo clippy --locked --workspace --all-targets` compiles and lints bench targets — bench code must be `-D warnings` clean (D-06).
- **Trusting `target/criterion/` as the record:** it is gitignored. Numbers must be transcribed into a committed `.planning/baselines/` document.
- **Comparing runs across different machines/profiles:** D-05 requires the environment metadata block to travel with the numbers.
- **Running heavy benches concurrently with capture tests:** shared `target/` PNG overwrites + CPU contention (AGENTS.md, D-05).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Statistical timing, outlier detection, regression comparison | N-run mean/median loops in a script | Criterion | Statistics, confidence intervals, comparison storage across runs are exactly what Phase 2 before/after claims need; hand-rolled versions miss outlier handling and are noisy on a 12-core shared desktop |
| Allocation counting | dhat / jemalloc / valgrind | ~40-line counting `GlobalAlloc` in bench binary | Mission requires safe Rust + minimal dep footprint; dhat is stale (2024-02) and unverified for safety [ASSUMED]; valgrind is an external tool, not reproducible in-repo |
| Peak RSS | `getrusage` via libc | `/proc/self/status` VmHWM parse | D-04 forbids FFI; the procfs file is plain text and stable on Linux |
| Workload opacity | Custom barriers | `std::hint::black_box` (already used in `performance.rs`) | std, safe, sufficient for these workloads |

**Key insight:** the only genuinely custom piece is the counting allocator, and it is ~40 lines of safe code with no edge cases beyond `Layout`-sized dealloc — hand-rolling it is cheaper and safer than any dependency here.

## Existing Harness Gap Analysis (research focus Q1)

`simulation/examples/performance.rs` (read in full this session) does:

| What it measures | Mechanism | Metric class covered |
|---|---|---|
| `Blood::new(&atlas)` init time | 9 iterations, sorted, median printed (µs) + `segments.storage_bytes()` | Runtime (partial — no stats/outliers) |
| 600 CPU frames, all cells | `Sim::tick(1/60)` + `Cell::advance` loop, wall ms | Runtime (partial — no stats) |
| Final state hash | bytemuck cast + fold | Correctness anchor only |

**Gaps vs the mission report's four metric classes:**

| Metric class | Existing coverage | Gap to fill in Phase 1 |
|---|---|---|
| Runtime | median init µs, 600-frame ms | Criterion statistics per hot path; anatomy build timing (currently unmeasured — `Atlas::build()` is only excluded, never timed) |
| Throughput | none printed as a rate | cells/sec for particle loop; bytes/sec for Blood::new (derive from fixed workload) |
| Peak RAM | none | VmHWM parse per bench process |
| Allocations | none | counting GlobalAlloc in bench binary |

Plus: no environment metadata, no committed artifact, not wired into `cargo bench`. The example stays (D-01) as a quick manual tool and as the GPU-parity companion referenced by CONCERNS.md; the Criterion benches are the recorded baseline.

## Build-time & Binary-size Methodology (research focus Q5)

**Clean workspace build time (protocol):**

1. `cargo clean` (workspace root) — full clean, not targeted; targeted clean (`cargo clean -p pulse-atlas`) would not reflect dependency compile cost and is not comparable across profile changes (BUILD-01 in Phase 2 tunes release profile).
2. Wall-clock `cargo build --workspace --release --locked` (measure with shell timing, e.g. `time` or `date +%s%3N` before/after).
3. Record: wall seconds, rustc/cargo version (`rustc -vV`), target triple, core count, RAM, whether the build was fully clean or incremental.

**Reproducibility caveats (verified this session):**
- CI uses `Swatinem/rust-cache@v2` (`.github/workflows/ci.yml`) — CI build times are NOT comparable to a local clean build. Record local clean-build numbers only.
- `[profile.dev] debug=0` is set; release profile is stock (no LTO/codegen-units overrides yet — that's BUILD-01/Phase 2). Record the profile settings that exist at baseline time so Phase 2's tuning comparisons are honest.

**Binary size:**
- `stat -c %s target/release/pulse-atlas` after `cargo build --workspace --release --locked`. Current measured value: **79,549,944 B (≈75.9 MiB)** — verified present in `target/release/` this session.
- Pitfall: this size is dominated by the embedded GLB assets (`include_bytes!` in `app/src/exterior.rs`, per STRUCTURE.md) and wgpu/eframe — record the byte count AND note the asset contribution so Phase 2 size deltas are interpreted correctly. Record whether the binary is stripped (stock release profile; do not assume — measure `file target/release/pulse-atlas` at baseline time).
- Also record `Cargo.lock` content hash (or commit it — it's committed anyway) so toolchain/dep drift is detectable.

**What to record for reproducibility (D-05), as a fixed metadata block:** rustc version + commit hash, cargo version, target triple (`x86_64-unknown-linux-gnu` — verify with `rustc -vV`), kernel (`7.3.8-arch1-1`), core count (12), RAM (31 GiB), GPU (NVIDIA GA106 / RTX 3060 Lite Hash Rate, Vulkan ICD present), build profile (release, stock settings), benchmark configuration (sample counts, workload constants), measurement date, git HEAD.

## Common Pitfalls

### Pitfall 1: `default-members = ["app"]` silently skips the new benches
**What goes wrong:** `cargo bench` or `cargo test` run only the `app` crate; simulation/anatomy benches never execute, and a "green" run proves nothing.
**Why it happens:** workspace root sets `default-members = ["app"]` (verified in Cargo.toml).
**How to avoid:** every bench/test command uses `--workspace` or `-p simulation` / `-p anatomy`; the validation commands below are written accordingly.
**Warning signs:** bench output lists only app targets; `cargo bench --workspace` output header shows the right crate.

### Pitfall 2: bench code fails `clippy --all-targets -D warnings`
**What goes wrong:** adding `benches/` makes `cargo clippy --locked --workspace --all-targets` lint bench code; `-D warnings` turns any lint into an error, blocking VER-01.
**Why it happens:** `--all-targets` includes bench targets.
**How to avoid:** write bench code clippy-clean from the start (no `unwrap` in non-assert paths, no unused vars — criterion closures often trip `clippy::unused_io_amount`-style lints rarely; run the gate immediately after adding benches).
**Warning signs:** clippy failure names a `benches/` file.

### Pitfall 3: Cargo.lock drift
**What goes wrong:** adding criterion changes Cargo.lock; if not committed, `--locked` fails for everyone else and CI.
**How to avoid:** commit Cargo.lock together with the Cargo.toml change; keep `--locked` on every invocation.

### Pitfall 4: VmHWM attribution inside one process
**What goes wrong:** reading VmHWM after bench #2 in the same process includes bench #1's peak; per-workload RSS numbers are wrong.
**How to avoid:** rely on cargo running each bench *target binary* as a separate process; keep one workload per bench target; print VmHWM at process end.
**Warning signs:** RSS numbers that don't scale with workload size.

### Pitfall 5: concurrent heavy runs corrupt numbers and artifacts
**What goes wrong:** CPU contention skews timings; capture tests overwrite shared PNGs under `target/`.
**How to avoid:** D-05 — run benchmarks sequentially, never concurrently with capture tests or physics edits; record that runs were isolated.

### Pitfall 6: baseline numbers live only in gitignored `target/`
**What goes wrong:** Criterion writes results to `target/criterion/` (gitignored); a rebuild wipes them and Phase 2 has nothing to compare against.
**How to avoid:** transcribe the measured table into a committed `.planning/baselines/` document; treat `target/criterion/` as raw scratch only.

### Pitfall 7: HEAD moved since the recorded gates
**What goes wrong:** STATE.md recorded gates green at HEAD e1947f0, but current HEAD is f1a7223 (docs-only commits since: codebase map, phase context). Gates were not re-run at f1a7223.
**How to avoid:** re-run the three gates at execution time on the actual HEAD before recording the baseline; the docs-only delta makes regression unlikely, but VER-01 demands fresh evidence.

## Code Examples

### VmHWM parser (safe std only)

```rust
// Reads peak resident set high-water mark in KiB. Linux-only; None elsewhere.
// Semantics: /proc/<pid>/status "VmHWM:" line, kB units (Linux proc(5)). [ASSUMED: man-page knowledge]
use std::fs;

fn peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            return rest.trim().trim_end_matches("kB").trim().parse().ok();
        }
    }
    None
}
```

### Counting allocator gated to workload windows (bench binary only) — SUPERSEDED by D-08 (safe-Rust rule binds bench binaries; statm sampling instead)

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub struct Counting { inner: System, enabled: AtomicBool, bytes: AtomicUsize, count: AtomicUsize }
pub static ALLOC: Counting = Counting { inner: System, enabled: AtomicBool::new(false),
    bytes: AtomicUsize::new(0), count: AtomicUsize::new(0) };

unsafe impl GlobalAlloc for Counting { /* required trait impl — the ONLY unsafe in the
   project, and it lives in a bench binary, not production code. */ }
```

**Compliance note:** `GlobalAlloc`'s trait *requires* `unsafe impl` — this is the one place safe-Rust purity needs a judgment call. Two readings: (a) the mission rule binds "changed code" in the workspace's production crates, and a bench-only wrapper with a trivially-correct delegation to `System` is acceptable; (b) strict reading forbids any `unsafe impl` anywhere. **This is an open question for the orchestrator/user** (see Open Questions #1). If reading (b) applies, drop allocation counting from Phase 1 and defer MEM-01 tooling to Phase 2 with a non-unsafe method (e.g., `/usr/bin/time -v` + periodic `/proc/self/statm` sampling — still safe, coarser).

### Criterion CLI for fast smoke runs

```bash
cargo bench --workspace --locked -- --sample-count 10   # quick verification mode [ASSUMED: flag names from training; verify with `cargo bench -- --help` at execution]
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Hand-rolled N-run timing loops | Criterion.rs with statistics + regression detection | Criterion 0.8.x line, active through 2026-12 | Phase 1 uses the current standard |
| `csv_output` feature for machine-readable results | deprecated in favor of cargo-criterion `--message-format=json` | noted in official Cargo.toml comments (fetched this session) | Don't enable `csv_output`; transcribe numbers into committed markdown instead |
| `real_blackbox` feature | legacy no-op ("no longer does anything", kept for semver) | official Cargo.toml comment | Never enable; `std::hint::black_box` is the real mechanism |
| `alloca` feature (new in 0.8) | memory-layout randomization to reduce alignment/cache bias | 0.8.x default set | Disabled here to minimize dep footprint; note it exists if Phase 2 wants lower-variance numbers |

**Deprecated/outdated:** `dhat` (last release 2024-02) — stale for this mission; rejected.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `VmHWM` semantics (cumulative high-water mark, kB, `/proc/<pid>/status`) per Linux proc(5) | Pattern 2 / Pitfall 4 | Low — stable kernel interface; parser degrades gracefully to `None`/N/A |
| A2 | `cargo bench` runs each bench target binary as a separate process | Pattern 2 / Pitfall 4 | Medium — if wrong, per-workload RSS isolation breaks; verify by running two bench targets and comparing printed RSS values |
| A3 | Criterion CLI flags `--sample-count` / `--measurement-time` exist for quick smoke runs | Code Examples / Validation | Low — verify with `cargo bench -- --help` at execution; if absent, use fewer iterations in workload constants instead |
| A4 | `dhat` is stale/unverified-for-safety, hence rejected | Standard Stack alternatives | Low — rejection is the conservative choice; no dependency on it either way |
| A5 | Throughput via Criterion's `Throughput` fn type exists in 0.8 | Pattern 1 | Low — deriving throughput from workload constants is equivalent and needs no Criterion API |
| A6 | Stock release profile leaves debug symbols/strip state unknown (binary is 75.9 MiB incl. assets) | Build-time methodology | Low — measure `file`/`strip` state at baseline time rather than assuming |
| A7 | Mission "safe Rust only" interpretation for a bench-binary `unsafe impl GlobalAlloc` | Code Examples / Open Questions #1 | **Medium-high** — needs user/orchestrator confirmation before implementing; fallback (sampling `/proc/self/statm`) is fully safe |

## Open Questions (RESOLVED)

> Resolutions locked by orchestrator decisions in 01-CONTEXT.md: Q1→D-08 (counting GlobalAlloc REJECTED — `unsafe impl` forbidden; statm sampling fallback), Q2→D-09 (baseline artifacts committed to `.planning/baselines/`), Q3→D-10 (CI does not run benches; local smoke runs only).

1. **Does the mission's safe-Rust rule bind bench binaries too?** The `GlobalAlloc` trait *requires* `unsafe impl`. CONTEXT.md D-04 restricts D-04's RSS method to safe code, and SAFETY-01 says "no unsafe blocks ... anywhere in changed code". Recommendation: ask the user; default to the fully-safe fallback (periodic `/proc/self/statm` sampling around workload windows, plus `/usr/bin/time -v` cross-check) if the strict reading applies. Allocation counting then becomes approximate — acceptable since MEM-01 is Phase 2 and Phase 1 only needs the metric *producible*.
2. **Where exactly do baseline artifacts live?** Recommendation: `.planning/baselines/phase1-2026-12-16.md` (committed summary table + metadata block), since `commit_docs: true` and `target/` is gitignored. Confirm with orchestrator if a different convention is preferred.
3. **Should CI run the benches?** Current `ci.yml` runs fmt/clippy/test only. Adding benches to CI would slow it (full statistical runs). Recommendation: keep CI as-is; add a fast smoke bench command to the local validation loop only, and record that decision.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo | all measurement | ✓ | 1.99.1 (2026-10-13) | — |
| criterion | PERF-01 benches | ✗ (not yet added — dev-dep to install) | 0.8.2 target | extend `performance.rs` if dep rejected (but PERF-01 names Criterion) |
| Vulkan ICD | capture parity tests (context only, not a Phase 1 gate) | ✓ | NVIDIA GA106 / RTX 3060 Lite Hash Rate | — |
| gnuplot | Criterion plot generation | ✗ | — | not needed: `plotters`/`html_reports` disabled |
| cargo-criterion | JSON output alternative | ✗ | — | not needed: transcribe to committed markdown |
| `/proc/self/status` | MEM-02 peak RSS | ✓ | Linux 7.3.8-arch1-1 | print N/A on non-Linux |

**Missing dependencies with no fallback:** criterion (install step in Wave 0 — justified per DEP rule; slopcheck [OK]).
**Missing dependencies with fallback:** gnuplot (feature disabled, no fallback needed).

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | std `cargo test` (no external framework — unchanged; TESTING.md confirms) |
| Config file | none — no new test config needed |
| Quick run command | `cargo bench --workspace --locked -- --sample-count 10` (smoke; verify flag per A3) |
| Full suite command | `cargo test --locked --workspace` + `cargo bench --workspace --locked` (full statistical runs) |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| PERF-01 | Benches for blood init, CPU particles, anatomy build compile and run green; numbers recorded | bench smoke + recorded artifact | `cargo bench --workspace --locked` then transcription into `.planning/baselines/` | ❌ Wave 0 (benches/ dirs + criterion dev-dep) |
| MEM-02 | Peak RSS printed per bench workload | bench stdout check | run bench, grep output for RSS line (e.g. `cargo bench -p simulation -- --sample-count 10 2>&1 \| grep -i 'rss\|hwm'`) | ❌ Wave 0 |
| VER-01 | fmt/clippy/test green on HEAD | gate commands | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo test --locked --workspace` | ✅ infrastructure exists; re-run on current HEAD f1a7223 |

### Sampling Rate

- **Per task commit:** `cargo fmt --all --check` + `cargo clippy --locked --workspace --all-targets -- -D warnings` (incremental ~4 s per STATE.md) 
- **Per wave merge:** `cargo test --locked --workspace` (28 tests, fast) + bench smoke run
- **Phase gate:** full `cargo bench --workspace --locked` green, baseline doc committed, gates re-recorded on final HEAD

### Wave 0 Gaps

- [ ] `simulation/benches/` + `[[bench]]` entries + `criterion` dev-dep in `simulation/Cargo.toml` (Cargo.lock update, committed)
- [ ] `anatomy/benches/` + `[[bench]]` entry + criterion dev-dep in `anatomy/Cargo.toml`
- [ ] `benches/common.rs` helper module (VmHWM parse, counting allocator if Q1 resolves to safe-allowed, workload constants shared with `performance.rs`)
- [ ] `.planning/baselines/` directory + baseline document template
- [ ] No test-framework install needed (std only)

## Security Domain

`security_enforcement: true`, ASVS level 1. This phase adds no network, auth, secrets, or persistence — it is local measurement tooling. Relevant ASVS coverage:

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | — |
| V3 Session Management | no | — |
| V4 Access Control | no | — |
| V5 Input Validation | yes (minor) | Defensive parsing of `/proc/self/status` (ignore unparsable lines, return `Option`); bench inputs are fixed constants, no user input |
| V6 Cryptography | no | — |

Known threat patterns: none material — benches run locally, read only procfs, write only `target/` and `.planning/`. The one judgment call is the `unsafe impl GlobalAlloc` question (Open Questions #1), which is a *policy* risk (mission compliance), not a vulnerability.

## Sources

### Primary (HIGH confidence)
- crates.io API (`/api/v1/crates/criterion`, `/crates/criterion/0.8.2`, downloads) — version 0.8.2 (2026-02-04), MSRV 1.86, 377.5M downloads, created 2017-12-02, not yanked
- github.com/criterion-rs/criterion.rs (via GitHub API + raw fetch): default branch `master`, pushed 2026-12-07; Cargo.toml feature list (default = rayon/plotters/cargo_bench_support/alloca; `real_blackbox` legacy no-op; `csv_output` deprecated); README quickstart (bench wiring, `criterion_main!`)
- criterion-rs.github.io/book — official docs site (fetched)
- slopcheck run: criterion **[OK]** on crates.io
- Codebase (verified this session): workspace `Cargo.toml` (default-members, resolver 3), `simulation/examples/performance.rs` (full read), `simulation/Cargo.toml`, `anatomy/Cargo.toml`, `app/Cargo.toml`, `.planning/codebase/{CONCERNS,STRUCTURE,TESTING}.md`, `.github/workflows/ci.yml`, `AGENTS.md`, `.planning/{REQUIREMENTS,STATE,config}.json`, `01-CONTEXT.md`
- Local probes: rustc/cargo 1.99.1, kernel 7.3.8-arch1-1, 12 cores, 31 GiB RAM, RTX 3060 (GA106), gnuplot absent, no `.claude/skills`/`.agents/skills`, `target/release/pulse-atlas` = 79,549,944 B, HEAD f1a7223

### Secondary (MEDIUM confidence)
- Linux `proc(5)` man-page semantics for `VmHWM` (stable kernel knowledge, not re-fetched)

### Tertiary (LOW confidence — flagged for validation)
- Cargo per-bench-target process isolation (A2); Criterion `--sample-count`/`--measurement-time` flags (A3); Criterion `Throughput` API (A5)

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — crates.io + official repo + slopcheck all verified this session
- Architecture: HIGH — cargo workspace layout verified against actual Cargo.tomls; criterion wiring from official README
- Pitfalls: HIGH — derived from verified repo state (default-members, ci.yml, target/ gitignore, HEAD drift)

**Research date:** 2026-12-16
**Valid until:** 2027-01-15 (30 days; criterion is stable, but re-verify `cargo bench -- --help` flags and HEAD before execution)
