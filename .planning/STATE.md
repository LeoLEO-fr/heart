# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-16)

**Core value:** Simulation stays physically correct and safe; every optimization is measured.
**Current focus:** Phase 2 — Aggressive Safe Optimization

## Current Position

Phase: 2 of 4 (Aggressive Safe Optimization)
Plan: 1 of 5 complete (02-01 done; 02-02 in progress — premise deviation, Option 2 chosen)
Status: Phase 2 plans verified (86b2e16) — ready to execute (5 sequential waves)
Last activity: 2026-12-16 — Wave 2 (02-02) hit Rule-4 checkpoint: route-table premise FALSE (routes fragmented into 30,116 runs, not 1,263 contiguous spans; literal ~10 KB design = silent semantic regression the parity gate can't catch). Orchestrator decision: OPTION 2 — position-preserving run-table (~240 KB, 92% reduction), must-have updated to achievable figure, full gate set + tracer re-derivation. Repo clean at cb4ed59 (no source committed).

Progress: [██░░░░░░░░] 25%

## Performance Metrics

**Velocity:**
- Total plans completed: 2
- Average duration: ~8.5 min
- Total execution time: ~0.3 hours

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 1 | 2 | ~17 min | ~8.5 min |

**Recent Trend:**
- Last 5 plans: none yet
- Trend: n/a

## Accumulated Context

### Decisions

- [Bootstrap]: GSD slash commands are user-initiated; orchestrator executes installed workflow docs directly and dispatches installed gsd-* subagents (OpenCode runtime registers all gsd agents).
- [Bootstrap]: Added Criterion benchmark harness in Phase 1 — mission forbids invented baselines.
- [Bootstrap]: workflow.use_worktrees=false — mission pins Phase 1 to main, Phase 2 to one experiment branch.
- [Sync]: local main was ahead 4 / behind 2 vs origin; merged with ort strategy, zero conflicts; post-sync HEAD bf3a247.

### Pending Todos

None yet.

### Phase 1 baseline (recorded 2026-12-16, HEAD ff1059c — see .planning/baselines/phase1-baseline.md)

- blood_init 5.7454 ms · cpu_particles 93.591 ms (≈85.6M cells/s) · atlas_build 2.7096 ms · mesh_vessels 27.891 ms
- Peak RSS: 19.8 MB / 24.5 MB / 74.9 MB · clean-build 60.55 s · binary 76.15 MiB (not stripped)
- Gates green on execution-time HEAD: fmt 0, clippy 0, test 28 passed/1 ignored

### Baseline (2026-12-16, HEAD e1947f0)

- rustc/cargo 1.99.1, Linux 7.3.8-arch1-1, 12 cores, 31 GiB RAM
- cargo fmt --all --check: exit 0
- cargo clippy --locked --workspace --all-targets -- -D warnings: exit 0 (3.9 s incremental)
- cargo test --locked --workspace: 28 passed, 0 failed, 1 ignored (capture test)

### Blockers/Concerns

- Parallel iOS/Metal and Android ports diverge on origin/main — do not rebase/force-push; merge-only workflow.
- Capture tests need Vulkan ICD and overwrite shared PNGs under target/ — run sequentially, not concurrently with physics edits.

## Deferred Items

| Category | Item | Status | Deferred At |
|----------|------|--------|-------------|
| *(none)* | | | |

## Session Continuity

Last session: 2026-12-16 21:45
Stopped at: Phase 2 ready to execute. Resume: execute-phase 2 wave-by-wave (02-01→02-05 sequential executors) → gsd-verifier → Phase 3. Backups live in /tmp/opencode/heart-plan-backups/.
Resume file: None

**Mission constraints (persistent):** SAFE RUST ONLY; no remote pushes; no destructive git; do not weaken tests; Phase 2 only on experiment/creative-evolution.