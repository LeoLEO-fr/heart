# Pulse Atlas — Optimization & Creative Evolution

## What This Is

Pulse Atlas is an offline Rust/wgpu/Vulkan/egui educational simulator of human circulation: procedural anatomy structures and a vessel graph (`anatomy`), cardiac timing, pressure/flow and ECG (`simulation`), and a window/renderer/shader/UI layer (`app`, bin `pulse-atlas`). UI defaults to Russian; `--en` switches to English. GPL-3.0-only. No runtime assets — everything ships in the binary.

This planning cycle serves an autonomous overnight mission: **Phase 1** = aggressive, safe Rust performance/memory optimization on `main`; **Phase 2** = creative experimentation on branch `experiment/creative-evolution`.

## Core Value

The simulation must stay physically correct and safe. Every optimization is measured against a recorded baseline and verified against the model's asserted physiology (5.04 L/min output, 120/80 mmHg) before it lands on main.

## Requirements

### Active

- [ ] PERF-01: Reproducible Criterion benchmark baseline exists for simulation/anatomy hot paths
- [ ] PERF-02: Measurable runtime improvements with no correctness regression
- [ ] MEM-01: Unnecessary heap allocations/copies eliminated in hot paths (measured)
- [ ] MEM-02: Peak resident memory measured; reduced where justified
- [ ] DEP-01: Dependency usage audited; unused overhead removed with justification
- [ ] BUILD-01: Release-profile tuning (LTO, codegen units) evaluated with binary-size/build-time measurements
- [ ] SAFETY-01: Safe Rust only — zero unsafe blocks, FFI, or inline assembly introduced
- [ ] VER-01: fmt --check, clippy -D warnings, and full workspace tests pass after every change group
- [ ] EXP-01: EXPERIMENTS.md backlog maintained and updated as ideas are explored
- [ ] EXP-02: Experimental features/prototypes implemented on the experiment branch with tests

### Out of Scope

- Pushing to remote — mission forbids remote writes
- unsafe/FFI optimizations — mission forbids them outright
- Physiology model changes — MODEL.md formulas are a contract, not an optimization target
- Deleting or weakening existing tests to force green results

## Context

- Workspace: `anatomy` -> `simulation` -> `app`; `default-members = ["app"]`, so verification needs `--workspace`.
- Capture tests are `#[ignore]` (need Vulkan ICD; RTX 3060 available) and compare GPU vs CPU particle integration — the strongest correctness gate for rendering/physics changes.
- Rust 1.99.1, edition 2024, resolver 3, `[profile.dev] debug=0`. Cargo.lock committed; keep `--locked`.
- Parallel iOS/Metal and Android ports exist in other sessions and diverge on origin/main — local main was 4 ahead / 2 behind at sync; merged cleanly (no conflicts).

## Constraints

- **Safety**: SAFE RUST ONLY — no unsafe, FFI, inline assembly (mission rule).
- **Git**: no force-push, no reset --hard, no clean -fd, no remote pushes (mission rule).
- **Model**: MODEL.md formulas + simulation/tests/model.rs hardcoded expectations are a contract.
- **Lockfile**: Cargo.lock committed; pass `--locked` to cargo commands.

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| GSD slash commands are user-initiated; orchestrator follows installed workflow docs directly and dispatches installed gsd-* subagents | Mission requires real GSD use without user interaction | — Pending |
| Benchmark harness (Criterion) added as Phase 1 | Mission forbids invented baselines; need reproducible measurements | — Pending |
| workflow.use_worktrees=false | Mission pins Phase 1 to main and Phase 2 to one experiment branch; worktree isolation would fight the branch invariant | — Pending |

---
*Last updated: 2026-12-16 after GSD planning bootstrap (brownfield, post-sync HEAD bf3a247)*