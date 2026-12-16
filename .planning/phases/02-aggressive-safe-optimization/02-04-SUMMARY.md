# 02-04-SUMMARY.md — Parallel CPU-fallback advance, D-12 measure-first (Wave 4)

**Plan:** 02-04 (Phase 02-aggressive-safe-optimization) · **Wave:** 4 of 5 · **Date:** 2026-12-16
**Tasks:** 2/2 · **Status:** COMPLETE — D-12 REJECTED (documented negative result), all gates green

## Deviation (documented)

The dispatched gsd-executor stalled twice on wave 3; the orchestrator took over wave 4 execution
manually, following 02-04-PLAN.md discipline exactly (Rule-1 process deviation, executor unavailable).

Design choice within the plan: the chunked parallel advance was implemented INLINE in the bench as the
measurement instrument (D-12 measure-first), so simulation/src/blood.rs and app/src/renderer.rs stay
UNTOUCHED given the negative result — matching the plan's artifact note (blood.rs ONLY if adopted; else
untouched). The inline helper calls the SAME Cell::advance per cell (parity-safe single source of truth).

## Tasks & commits

| Task | Commit | What landed |
|---|---|---|
| 1 — instrument + baseline | 7a77a5c | parallel_advance.rs bench (cpu_particles harness shape, constants unchanged) + [[bench]] wiring; single-thread baseline 97.628 ms |
| 2 — measure + decide | c4fb105 | parallel bench_function added; 02-METRICS-parallel.md — measured negative result, REJECTED |

## Measured decision (D-12, deterministic numeric rule)

| Path | Median | CI | Throughput |
|---|---|---|---|
| single_thread | 92.747 ms | [92.392, 93.201] | ~86.3M cells/s |
| parallel (12-core) | 154.07 ms | [153.50, 154.79] | ~52.0M cells/s |

improvement_pct = -66.1% (parallel SLOWER). ADOPT requires (1) parallel CI upper < single-thread CI lower
AND (2) improvement_pct >= 5. BOTH FAIL -> REJECT. Root cause: ~12 scoped threads spawned PER FRAME
(~7,200 spawns over 600 frames); sync overhead (~61 ms) far exceeds the compute saving. Matches RESEARCH
Parallelism section (sync overhead may eat it). rayon NOT adopted (D-15).

## Outcome

- No adoption code landed — blood.rs + renderer.rs UNTOUCHED (GPU compute branch never touched anyway).
- Bench KEPT (documents the measurement, per plan).
- Negative result documented in 02-METRICS-parallel.md (medians, CIs, improvement_pct, root cause, env).

## Gate outcomes (all passed)

- fmt 0 · clippy -D warnings --all-targets 0 · test 33 passed / 1 ignored
- Safe-Rust grep: only mobile.rs:19 + lib.rs:63 — zero new unsafe, zero new deps
- MODEL.md + simulation/tests/model.rs byte-identical
- Capture tests NOT run (no adoption landed; nothing to parity-gate — D-08 applies only if adopted)

## Constraints honored

- D-12 measure-first; decision by measurement, not opinion. D-04 std-only safe threads. D-15 no rayon.
- Workload constants unchanged (D-02 comparability). LOCAL COMMITS ONLY. STATE/ROADMAP untouched.

## Ready for next wave

Wave 5 (02-05: dependency audit + release-profile levers) can proceed. blood.rs is at its post-02-02
run-table state (untouched by this wave). The parallel_advance bench remains as a documented instrument.