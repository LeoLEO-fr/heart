# Pulse Atlas — Optimization & Creative Evolution

## What This Is

Pulse Atlas is an offline Rust/wgpu/Vulkan/egui educational simulator of human circulation: procedural anatomy structures and a vessel graph (`anatomy`), cardiac timing, pressure/flow and ECG (`simulation`), and a window/renderer/shader/UI layer (`app`, bin `pulse-atlas`). UI defaults to Russian; `--en` switches to English. GPL-3.0-only. No runtime assets — everything ships in the binary.

The v1.0 mission (baseline → aggressive optimization → verification → creative experiments) is COMPLETE (main frozen at 8fc0475; experiment branch cb15ce4, never merged). The CURRENT milestone is v1.1 below.

## Core Value

The simulation must stay physically correct and safe. Every optimization is measured against a recorded baseline and verified against the model's asserted physiology (5.04 L/min output, 120/80 mmHg) before it lands on main.

## Current Milestone: v1.1 Runtime Memory Optimization

**Goal:** Reduce the app's runtime peak RSS from ~944 MB steady-state / ~1.29 GB startup peak to <= 400 MB max, measured.

**Target features:**
- Runtime RSS baseline + per-stage breakdown of the running app (identify top memory consumers)
- Reduction of the dominant consumers (assets/meshes/buffers/UI) with measured before/after
- Startup spike reduction; honest ceiling documented if the 400 MB target is unreachable
- Regression gates: physiology contract, capture parity, safe-Rust, fmt/clippy/test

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
- [ ] RAM-01: App runtime RSS baseline measured on the running release binary (startup + steady-state VmHWM/VmRSS), with per-stage breakdown identifying top memory consumers
- [ ] RAM-02: Steady-state and peak runtime RSS reduced to <= 400 MB max where measurement justifies; measured before/after; honest ceiling documented if unreachable
- [ ] RAM-03: Zero new unsafe; physiology contract byte-identical; gates green; capture parity preserved (no visual regression)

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

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via /gsd-transition): requirements invalidated → Out of Scope; validated → Validated with phase reference; new requirements → Active; decisions → Key Decisions.

**After each milestone** (via /gsd-complete-milestone): full review; Core Value check; Out-of-Scope audit; Context update.

---
*Last updated: 2026-12-16 — milestone v1.1 (Runtime Memory Optimization) started; v1.0 complete*