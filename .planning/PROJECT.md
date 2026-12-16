# Pulse Atlas — Optimization & Creative Evolution

## What This Is

Pulse Atlas is an offline Rust/wgpu/Vulkan/egui educational simulator of human circulation: procedural anatomy structures and a vessel graph (`anatomy`), cardiac timing, pressure/flow and ECG (`simulation`), and a window/renderer/shader/UI layer (`app`, bin `pulse-atlas`). UI defaults to Russian; `--en` switches to English. GPL-3.0-only. No runtime assets — everything ships in the binary.

Both milestones are COMPLETE: **v1.0** (baseline → aggressive optimization → verification → creative experiments) and **v1.1** (runtime memory optimization). See `.planning/MILESTONES.md`. v1.1 outcome: the <= 400 MB runtime peak is measured-unreachable on current main (1.24 GB); the honest ceiling is documented and the phase verified passed via the roadmap's explicit ceiling clause.

## Core Value

The simulation must stay physically correct and safe. Every optimization is measured against a recorded baseline and verified against the model's asserted physiology (5.04 L/min output, 120/80 mmHg) before it lands on main.

## Requirements

### Validated

- ✓ PERF-01: Reproducible Criterion benchmark baseline — v1.0 (Phase 1, ff1059c)
- ✓ PERF-02: Measurable runtime improvements, no correctness regression — v1.0 (blood_init -47.8%, atlas_build -12.7%, asset_decode -88.7%)
- ✓ MEM-01: Heap allocations/copies eliminated in hot paths — v1.0 (route storage -91.7%, segment storage -38.6%, vertex capacity -457,320)
- ✓ MEM-02: Peak resident memory measured; reduced where justified — v1.0 (bench RSS -6,652/-5,640/-1,784 kB) + v1.1 (runtime RSS measured)
- ✓ DEP-01: Dependency usage audited — v1.0 (zero unused; rayon justified out)
- ✓ BUILD-01: Release-profile tuning evaluated — v1.0 (strip=true -6.5%; LTO/CGU rejected by measurement)
- ✓ SAFETY-01: Safe Rust only — v1.0 + v1.1 (whitelist mobile.rs:19 + lib.rs:63 only)
- ✓ VER-01: fmt/clippy/tests pass after every change group — v1.0 + v1.1 (gates green at every HEAD)
- ✓ EXP-01: EXPERIMENTS.md backlog maintained — v1.0
- ✓ EXP-02: Experimental features on experiment branch with tests — v1.0 (E-01 pool +35.9%, E-04 lead selector; 14 tests)
- ✓ RAM-01: Runtime RSS baseline + per-stage breakdown — v1.1 (Phase 5: startup VmHWM 1.24 GB, steady 871-933 MiB High / 369 Low / 387 Medium; six §6 measurements; consumer attribution)
- ✓ RAM-02: Runtime RSS reduced <= 400 MB where justified; honest ceiling if unreachable — v1.1 SATISFIED VIA CEILING CLAUSE (target NOT met: peak 1.24 GB measured; ceiling documented, not claimed as success)
- ✓ RAM-03: Zero new unsafe; physiology byte-identical; gates green; capture parity — v1.1

### Active

(none — next milestone TBD)

### Out of Scope

- Pushing to remote — mission forbids remote writes
- unsafe/FFI optimizations — mission forbids them outright
- Physiology model changes — MODEL.md formulas are a contract, not an optimization target
- Deleting or weakening existing tests to force green results
- Cache eviction as a path to <= 400 MB — measured negative (freed pages not returned; arena/baseline retention dominates); remaining levers are arena-discipline experiments or KTX2 (D-15-gated), not adopted

## Context

- Workspace: `anatomy` -> `simulation` -> `app`; `default-members = ["app"]`, so verification needs `--workspace`.
- Capture tests are `#[ignore]` (need Vulkan ICD; RTX 3060 available) and compare GPU vs CPU particle integration — the strongest correctness gate for rendering/physics changes.
- Rust 1.99.1, edition 2024, resolver 3, `[profile.dev] debug=0`. Cargo.lock committed; keep `--locked`.
- Runtime RAM (measured on main, v1.1): startup VmHWM ~1.24 GB; steady 871-933 MiB (High), 369 MiB (Low), 387 MiB (Medium). Dominant consumer = allocator arena/baseline retention (~240-650 MiB gap), beyond cache eviction. GPU-side textures/buffers are device-local VRAM (0 RSS).
- Parallel iOS/Metal and Android ports exist in other sessions and diverge on origin/main — merge-only workflow; local main ~102 ahead / 0 behind origin.

## Constraints

- **Safety**: SAFE RUST ONLY — no unsafe, FFI, inline assembly (mission rule; whitelist mobile.rs:19 + lib.rs:63, never touch).
- **Git**: no force-push, no reset --hard, no clean -fd, no remote pushes (mission rule).
- **Model**: MODEL.md formulas + simulation/tests/model.rs hardcoded expectations are a contract.
- **Lockfile**: Cargo.lock committed; pass `--locked` to cargo commands.

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| GSD slash commands user-initiated; orchestrator follows installed workflows + dispatches gsd-* subagents | Mission requires real GSD use | ✓ Good |
| Criterion benchmark harness (Phase 1) | Mission forbids invented baselines | ✓ Good |
| workflow.use_worktrees=false | Mission pins phases to main/one branch | ✓ Good |
| RSS via /proc sampling only (no counting GlobalAlloc) | Counting allocator needs unsafe impl | ✓ Good |
| D-02: re-measure baseline on main before deltas | 944 MB/1.29 GB were experiment-branch figures | ✓ Good |
| D-07 honest ceiling (document, don't fabricate) | <= 400 MB peak measured-unreachable | ✓ Good |
| D-12 measure-first, adopt only >= 5% measured | Wave 4 / wave 2 negative results | ✓ Good |
| T1 pixel eviction REJECTED+REVERTED | RSS ~0%, ±195 MiB volatility swamps 192 MiB signal | ✓ Good (honest negative) |
| T2 mesh KEEP-AS-IS / T3 ordering already optimal | Value <5% / no measured overlap | ✓ Good (documented no-change) |
| Use deterministic retained_bytes for cache signals | Wall-clock RSS unresolvable for cache-sized signals | ✓ Good (method lesson) |

## Evolution

This document evolves at phase transitions and milestone boundaries.

---
*Last updated: 2026-12-16 — milestone v1.1 (Runtime Memory Optimization) COMPLETE; honest ceiling documented; both milestones shipped*
