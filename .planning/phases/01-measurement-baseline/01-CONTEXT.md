# Phase 1: Measurement Baseline - Context

**Gathered:** 2026-12-16
**Status:** Ready for planning
**Mode:** autonomous (mission-driven; decisions derived from mission constraints + codebase map — smart-discuss equivalent, no user interview)

<domain>
## Phase Boundary

Deliver reproducible measurements for the Pulse Atlas workspace so that later optimization claims are verifiable, not invented. Scope: a benchmark/measurement harness plus recorded baseline numbers (benchmark latency, binary size, build time, peak RSS) and environment metadata. No optimization changes to production code in this phase — measuring only. Optimization itself is Phase 2.

</domain>

<decisions>
## Implementation Decisions

### Harness foundation
- **D-01:** Build on the existing `simulation/examples/performance.rs` harness (identified in `.planning/codebase/CONCERNS.md`) rather than replacing it. Whether to add Criterion (dev-dependency) or extend the existing harness is decided by research — mission allows "Criterion or existing project benchmarks where appropriate". Any new dependency must be justified in writing (DEP rule).
- **D-02:** Benchmarks must cover the hot paths named in CONCERNS.md: simulation integration (`simulation/src/blood.rs`), anatomy graph/mesh construction, and the CPU particle update path.

### Measurement targets
- **D-03:** Baseline metrics to record: (a) benchmark latency/throughput per hot path, (b) release binary size of `pulse-atlas`, (c) clean workspace build time, (d) peak resident memory of benchmark runs.
- **D-04:** Peak RSS must be measured with safe Rust only — e.g., parsing `/proc/self/status` (`VmHWM`) — no FFI, no unsafe.
- **D-05:** Environment metadata recorded alongside numbers: rustc/cargo version, kernel, core count, RAM, GPU (RTX 3060 via Vulkan ICD), build profile, benchmark configuration. Reproducibility: fixed workload parameters; never run two heavy benchmarks concurrently.

### Verification posture
- **D-06:** fmt/clippy/test gates must be green on HEAD before any optimization commits (already recorded in `.planning/STATE.md` baseline section, HEAD e1947f0). Benchmark harness code itself must pass the same gates (`--workspace`, `--locked`).
- **D-07:** The physiology contract is untouched in this phase: `MODEL.md` formulas and `simulation/tests/model.rs` expectations (5.04 L/min, 120/80 mmHg) must remain exactly as-is.


### Orchestrator decisions (autonomous, locking research open questions)
- **D-08:** SAFE RUST binds bench binaries too — the counting `GlobalAlloc` approach is REJECTED (it requires `unsafe impl`). Use the fully-safe `/proc/self/statm` sampling fallback for allocation/memory metrics. No unsafe anywhere in the workspace.
- **D-09:** Baseline artifacts live in committed `.planning/baselines/` (Criterion results in gitignored `target/criterion/` must be transcribed).
- **D-10:** CI does not run benches; local smoke runs only. Criterion is added as a dev-dependency with `default-features = false, features = ["cargo_bench_support"]` (justified: mission baseline requirement, minimal footprint per research).
- **D-11:** `simulation/examples/performance.rs` stays as the manual tool; three Criterion bench targets are added alongside it (blood init, CPU particles, anatomy build) per research.
### The agent's discretion
- Exact benchmark suite composition, Criterion vs hand-rolled harness choice, and measurement tooling details are at the agent's discretion, subject to D-01–D-07.

</decisions>

<specifics>
## Specific Ideas

- Mission final report requires a comparison table (Runtime / Throughput / Peak RAM / Allocations) with only actually measured values — the harness should make those four metric classes directly producible.
- Allocation counting/bytes measurement is requested by the mission (MEM-01); research should identify a safe-Rust approach (e.g., a counting allocator wrapper in the benchmark binary, not production code).

</specifics>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project rules
- `AGENTS.md` — verification commands (`cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`), capture-test rules, shader prelude rules, Cargo.lock `--locked` rule.
- `MODEL.md` — formulas and parameter limits; the physiology contract benchmarks must not disturb.

### Mission planning
- `.planning/PROJECT.md` — constraints (safe Rust only, no remote pushes, no destructive git).
- `.planning/REQUIREMENTS.md` — PERF-01, MEM-02, VER-01 definitions.
- `.planning/STATE.md` — baseline gate results already recorded (HEAD e1947f0).

### Codebase intelligence
- `.planning/codebase/CONCERNS.md` — hotspots: duplicated CPU/GPU `Cell::advance` (`simulation/src/blood.rs` vs `app/src/flow.wgsl`), per-frame seed-buffer upload in `app/src/renderer.rs` `Draw::prepare`, route indirection in WGSL kernel, model rebuilds inside render callback; existing harness `simulation/examples/performance.rs`.
- `.planning/codebase/TESTING.md` — test structure and the `#[ignore]` capture tests.
- `.planning/codebase/STRUCTURE.md` — where examples/benches live.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `simulation/examples/performance.rs` — existing performance harness; extend, don't replace.
- `anatomy/examples/export.rs`, `anatomy/examples/catalog.rs` — example binary patterns to follow for any new bench/example binaries.
- Capture tests (`app/src/capture.rs`, `#[ignore]`) — GPU-vs-CPU correctness gate; runnable with Vulkan ICD on this machine (RTX 3060).

### Established Patterns
- Cargo workspace with `default-members = ["app"]` — workspace-wide commands need `--workspace`; benches/examples must be wired into the right crate.
- `[profile.dev] debug=0`; Cargo.lock committed — keep `--locked` on every cargo invocation.

### Integration Points
- Benchmark binaries belong to `simulation` (integration hot paths) and possibly `anatomy` (graph/mesh construction); app binary size measured via `cargo build --workspace --release`.

</code_context>

<deferred>
## Deferred Ideas

- Actual optimizations (allocation reduction, hot-path rewrites, WGSL kernel changes, release-profile tuning, dependency audit) — all Phase 2 scope.
- Creative experimentation — Phase 4, on `experiment/creative-evolution` branch only.

</deferred>

---
*Phase: 01-measurement-baseline*
*Context gathered: 2026-12-16*