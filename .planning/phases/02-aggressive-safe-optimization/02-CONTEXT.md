# Phase 2: Aggressive Safe Optimization - Context

**Gathered:** 2026-12-16
**Status:** Ready for planning
**Mode:** autonomous (mission-driven; decisions derived from mission constraints + Phase 1 baseline + codebase map — smart-discuss equivalent, no user interview)

<domain>
## Phase Boundary

Deliver measurable performance/memory improvements on `main` with a written technical justification per change group. Scope: optimizing EXISTING functionality only — no new features (that is Phase 4). The physiology contract is invariant; the Phase 1 baseline exists for before/after comparison. All work stays on `main` (the experiment branch comes later, in Phase 4).

</domain>

<decisions>
## Implementation Decisions

### Optimization targets (from verified codebase intelligence)
- **D-01:** Optimization groups target the hotspots verified in `.planning/codebase/CONCERNS.md`: (a) full per-frame seed-buffer upload in `app/src/renderer.rs` `Draw::prepare`, (b) route indirection `segments[routes[k]]` in the `app/src/flow.wgsl` compute kernel, (c) model/geometry rebuilds stalling inside the render callback, (d) duplicated CPU/GPU `Cell::advance` implementations (`simulation/src/blood.rs` vs `app/src/flow.wgsl`) as a maintainability/drift risk, plus allocation reduction in the four benched hot paths (blood init, CPU particles, atlas build, vessel mesh).
- **D-02:** Every optimization is measured against the Phase 1 baseline protocol (`.planning/baselines/phase1-baseline.md`): same Criterion workload constants, full statistical run as the phase-gate measurement, sequential runs (never concurrent), environment metadata recorded. Before/after numbers per group; only comparable, actually measured values enter the report.

### Invariants
- **D-03:** Physiology contract invariant: `MODEL.md` + `simulation/tests/model.rs` (5.04 L/min, 120/80 mmHg) byte-identical unless a deliberate model change is justified — none planned in this phase.
- **D-04:** SAFE RUST ONLY — no unsafe blocks, unsafe fn, FFI, or inline assembly anywhere. Improvements via safe means: data layout, algorithmic complexity, ownership/borrowing, removing copies, safe parallelism.
- **D-05:** Each optimization group = atomic commit(s) with written justification + measured before/after. No blind rewrites — "do not rewrite code merely because a different implementation looks more sophisticated." Do not delete or weaken tests.

### Dependencies & build
- **D-06:** Dependency audit (DEP-01): inspect usage of every dependency; remove unused overhead with justification; any added dependency needs written justification (precedent D-10: criterion minimal features).
- **D-07:** Release-profile tuning (BUILD-01): evaluate LTO (thin vs fat), codegen-units, opt-level; measure binary size, build time, and benchmark impact; keep only justified settings. Honest reporting note: the binary is GLB-asset-dominated (~76 MiB), so code-size deltas will be marginal against asset bulk.

### Verification & measurement discipline
- **D-08:** Capture tests (GPU-vs-CPU particle integration, `#[ignore]`, Vulkan ICD available on this machine) run after physics/render-adjacent changes, sequentially, never concurrently with bench runs (measurement accuracy + shared PNG overwrite under `target/`).
- **D-09:** Concurrency: investigate parallelism only where safe and beneficial; avoid introducing unnecessary synchronization; evaluate async overhead.
- **D-10:** Gates after every change group: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` (VER-01). Cargo.lock committed with dependency changes; `--locked` everywhere.

### The agent's discretion
- Which optimization groups to pursue and in what order, based on research + measured impact. Prioritize measurable engineering improvement over diff size or commit count.

</decisions>

<specifics>
## Specific Ideas

- The mission final report needs a comparison table (Runtime / Throughput / Peak RAM / Allocations) with only actually measured values — Phase 2 must produce comparable measured values against the Phase 1 baseline for those four metric classes.
- Allocation-count measurement: reuse the safe statm/VmHWM sampling helpers already proven in the bench harness (D-08 of Phase 1 rejects counting GlobalAlloc as unsafe).

</specifics>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Baseline & verification contract
- `.planning/baselines/phase1-baseline.md` — the "before" numbers: blood_init 5.7454 ms, cpu_particles 93.591 ms (≈85.6M cells/s), atlas_build 2.7096 ms, mesh_vessels 27.891 ms; peak RSS 19,848/24,488/74,908 kB; clean-build 60.55 s; binary 79,855,568 B; full environment metadata.
- `.planning/phases/01-measurement-baseline/01-VERIFICATION.md` — protocol notes: Phase 2 must use full statistical bench runs matching the baseline protocol; interpret binary-size deltas against the GLB-dominated ~76 MiB baseline.
- `.planning/REQUIREMENTS.md` — PERF-02, MEM-01, MEM-02 (reduction), DEP-01, BUILD-01, SAFETY-01, VER-01.

### Project rules
- `AGENTS.md` — verification commands, capture-test rules, shader prelude rule (`frame.wgsl` concatenated before BOTH `scene.wgsl` and `flow.wgsl` — edits affect both passes), Cargo.lock `--locked` rule, `default-members=["app"]` → `--workspace`.
- `MODEL.md` — formulas and parameter limits; the physiology contract.

### Codebase intelligence
- `.planning/codebase/CONCERNS.md` — the verified hotspot list (D-01 targets).
- `.planning/codebase/ARCHITECTURE.md`, `STRUCTURE.md`, `CONVENTIONS.md`, `TESTING.md` — where to optimize and how.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- Criterion bench targets (`simulation/benches/`: blood_init, cpu_particles; `anatomy/benches/`: atlas_build, mesh_vessels) with safe VmHWM/statm helpers — the before/after measurement instrument, already verified green in Phase 1.
- Capture tests (`app/src/capture.rs`, `#[ignore]`) — GPU-vs-CPU correctness gate for render/physics changes.
- `simulation/examples/performance.rs` — manual comparison tool (keep byte-identical unless a deliberate justified change).

### Established Patterns
- Atomic commits per task; bench code passes clippy `-D warnings --all-targets`; zero-`unsafe` grep gate.
- Shader prelude sharing (`frame.wgsl` → `scene.wgsl` + `flow.wgsl`).

### Integration Points
- `simulation/src/blood.rs` (integration hot loop), `app/src/renderer.rs` `Draw::prepare` (upload path), `app/src/flow.wgsl` (compute kernel), anatomy graph/mesh builders, workspace `Cargo.toml` profiles + dependencies.

</code_context>

<deferred>
## Deferred Ideas

- New features, prototypes, creative experimentation — Phase 4, on `experiment/creative-evolution` branch only.
- iOS/Metal and Android port divergence handling — other sessions own those; merge-only workflow, no rebase/force-push here.
- Remote pushes — forbidden by the mission.

</deferred>

---
*Phase: 02-aggressive-safe-optimization*
*Context gathered: 2026-12-16*