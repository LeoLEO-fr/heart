---
phase: 02-aggressive-safe-optimization
plan: 02
subsystem: infra
tags: [wgpu, vulkan, compute-shader, memory, route-table, rust, wgsl, parity, optimization]

# Dependency graph
requires:
  - phase: 02-01
    provides: reserve-driven allocation reduction in blood_init/atlas_build/mesh_vessels (adjacent blood_init baseline 5.4001 ms)
  - phase: 01
    provides: phase-1 baseline (Segment bytes 7,206,420; blood_init 5.7454 ms; RSS 19,848 kB)
provides:
  - Run-table route storage: Vec<Run{base,len}> (30,116 runs) + Vec<Route{first_run,run_count}> (1,263) replacing 757,685-entry per-entry indirection — route storage 3,030,740 B -> 251,032 B (-91.7%)
  - Atomic CPU/GPU contract edit (blood.rs + flow.wgsl + renderer.rs in one commit) with run-local Cell state [offset, progress, run, route_id]
  - Exact particle positions preserved (run-table reproduces the same fragmented geometry sequence); capture parity GPU-vs-CPU within 0.001 on both variants
affects: [future memory-optimization phases, tracer.rs edge-case semantics, model.rs structural tests, flow.wgsl binding layout]

# Tech tracking
tech-stack:
  added: []  # no new libraries; safe Rust only (zero new unsafe)
  patterns:
    - Run-table indirection: routes reference maximal-contiguous geometry runs instead of per-entry indices
    - Atomic CPU/GPU shader contract edit: blood.rs Segments layout + flow.wgsl bindings + renderer.rs bind group changed in ONE commit (no divergence window)
    - Constant-sync literal pinning: tracer wgsl_matches_rust_constants keeps workgroup-64 / clamp / 137 / 0.68 / 0.618034 / 38 / 26 byte-identical across CPU and GPU
    - Position-preserving restructuring: geometry sequence identical, so observable behavior is unchanged

key-files:
  created:
    - .planning/phases/02-aggressive-safe-optimization/02-METRICS-routes.md
  modified:
    - simulation/src/blood.rs
    - app/src/flow.wgsl
    - app/src/renderer.rs
    - simulation/tests/model.rs
    - simulation/tests/tracer.rs
    - .planning/phases/02-aggressive-safe-optimization/02-02-PLAN.md

key-decisions:
  - "Option 2/Option 1 (run-table) chosen over the literal ~10 KB / 1,263-contiguous-span design: routes are measurably fragmented into 30,116 runs, so a per-route (base,len) pair would index wrong geometry — a silent semantic regression the parity gates cannot catch. Run-table delivers a verified ~91.7% route-storage reduction with EXACT positions preserved (D-11 intent)."
  - "D-18: the two model.rs structural tests (shared_segments_preserve_every_route, every_vessel_has_a_guide) re-derived to pin the new run-table representation; the binding invariant is the physiology contract (5.04 L/min, 120/80 mmHg) + MODEL.md, kept byte-identical. Pinning new exact behavior, NOT weakening (D-05)."
  - "Keep public field name `routes` (now Vec<Route>) so ui/mod.rs storage-limit gate compiles unchanged; GPU bindings 3 = runs, 4 = routes."

patterns-established:
  - "Run-table Segments layout with route_geometry(route_id) helper for route-ordered geometry access"
  - "Run-walk advance: cross a run's last segment -> next run within route; cross route's last run -> wrap to first_run"

requirements-completed: [MEM-01, MEM-02, SAFETY-01, VER-01]

# Metrics
duration: 16min
completed: 2026-12-16
---

# Phase 02 Plan 02: Run-Table Route Storage Summary

**Replaced the 757,685-entry per-entry route indirection with a run-table of 30,116 maximal-contiguous runs + 1,263 route records — route storage cut 91.7% (3,030,740 B -> 251,032 B; total storage_bytes 7,206,420 -> 4,426,712) with EXACT particle positions preserved, and blood_init init latency halved (6.00 -> 3.02 ms).**

## Performance

- **Duration:** ~16 min (first commit 0f35158 01:23:38Z -> completion 01:39:13Z)
- **Started:** 2026-12-16T01:23:38Z
- **Completed:** 2026-12-16T01:39:13Z
- **Tasks:** 5 (plan revision, atomic source, gate/capture verification, bench+metrics, summary)
- **Files modified:** 6 source/test + 2 planning docs

## Accomplishments

- Run-table route storage landed atomically: CPU `blood.rs` (Segments/Cell/advance/Blood::new) + GPU `flow.wgsl` (bindings 3=runs, 4=routes, run-walk gather) + `renderer.rs` (bind group) in ONE commit — no CPU/GPU divergence window.
- Route storage reduced 91.7%: 3,030,740 B (757,685 u32) -> 251,032 B (30,116 runs x 8 B + 1,263 routes x 8 B). Total `storage_bytes` 7,206,420 -> 4,426,712 (-38.6%), arithmetically verified (4,175,680 geometry + 240,928 runs + 10,104 routes).
- Exact observable behavior preserved: the run-table reproduces the same fragmented geometry sequence, so particle positions are unchanged. Capture parity (`assert_parity`, tolerance 0.001) passes on BOTH the default (1408x940) and SMALL=1 PULSE_CPU=1 (960x660) variants.
- Physiology contract byte-identical: 5.04 L/min + 120/80 mmHg tests pass unchanged; MODEL.md untouched.
- blood_init init latency halved: 6.0028 ms -> 3.0155 ms (-49.8%), measured as an adjacent in-session before/after pair.

## Task Commits

Each task was committed atomically:

1. **Task 1: Revise plan to run-table design + deviation note** - `0f35158` (docs)
2. **Task 2: Atomic run-table source (blood.rs + flow.wgsl + renderer.rs + re-derived model.rs/tracer.rs)** - `7d9f5ac` (feat)
3. **Task 3: Gate + capture parity verification** — all gates pass; evidence transcribed into 02-METRICS-routes.md (capture outputs stay gitignored under target/phase2-capture/)
4. **Task 4: Bench + route-storage metrics** - `1602963` (docs)
5. **Task 5: SUMMARY** — this commit

## Files Created/Modified

- `simulation/src/blood.rs` - Run-table Segments (`Vec<Run{base,len}>` + `Vec<Route{first_run,run_count}>`), run-local Cell state `[offset, progress, run, route_id]`, run-walk `advance`, run-based seed/guide placement, `route_geometry` helper
- `app/src/flow.wgsl` - binding 3 = runs array, binding 4 = routes array; gather `segments[runs[r].base+o]` with per-route run-walk + wrap; workgroup-64 + clamp literals preserved
- `app/src/renderer.rs` - Gpu::new binds runs at binding 3, routes at binding 4; CPU fallback unchanged (calls Cell::advance)
- `simulation/tests/model.rs` - 2 structural tests re-derived to pin run-table semantics (D-18); physiology tests untouched
- `simulation/tests/tracer.rs` - 4 advance edge cases re-derived to run-walk semantics; constant-sync test unchanged and passing
- `.planning/phases/02-aggressive-safe-optimization/02-METRICS-routes.md` - measured before/after (storage, latency, RSS), premise failures, deviation rationale, env metadata + contamination caveat
- `.planning/phases/02-aggressive-safe-optimization/02-02-PLAN.md` - objective/must_haves revised to run-table + DEVIATION NOTE block

## Decisions Made

- **Option 2/Option 1 (run-table) over literal ~10 KB:** routes are measurably fragmented into 30,116 maximal-contiguous runs (avg 25.2, max 489), not 1,263 contiguous spans. A per-route (base,len) pair would index wrong geometry for ~all routes — a silent semantic regression that GPU-vs-CPU parity and physiology tests cannot catch. The run-table delivers a verified ~91.7% route-storage reduction with EXACT positions preserved. Option 3 (literal ~10 KB) REJECTED.
- **D-18 structural re-derivation:** the two model.rs structural tests pin the INTERNAL route-slot representation; eliminating per-slot storage breaks them. Re-derived to pin the new run-table semantics (pinning, NOT weakening per D-05). Binding invariant = physiology contract + MODEL.md, byte-identical.
- **Keep field name `routes`:** now `Vec<Route>` so the ui/mod.rs storage-limit gate compiles unchanged.

## Deviations from Plan

### Documented deviation (escalated, orchestrator-resolved)

**Premise failure -> run-table instead of literal ~10 KB.** The plan's original must-have (~10 KB / 1,263 contiguous spans) was measurably FALSE before any source edit. Resolved by orchestrator decision (Option 2/Option 1 run-table + D-18 structural re-derivation), documented in the plan's DEVIATION NOTE and committed at `0f35158` BEFORE any source change. This is a planned, documented deviation — not hidden.

### Auto-fixed Issues

**1. [Rule 3 - Blocking] u32/usize type mismatch in guide cursor (blood.rs)**
- **Found during:** Task 2 (atomic source)
- **Issue:** `cursor += len` where `len` is usize but `cursor` was u32 — no `AddAssign<usize>` for u32.
- **Fix:** changed `cursor` to `usize`.
- **Committed in:** `7d9f5ac` (part of task commit)

**2. [Rule 3 - Blocking] borrow-after-move in tracer.rs `single_route`**
- **Found during:** Task 2 (test re-derivation)
- **Issue:** `geometry.len()` read after `geometry` was moved into the struct.
- **Fix:** compute `let len = geometry.len()` before the move.
- **Committed in:** `7d9f5ac`

**3. [auto] rustfmt formatting** — `cargo fmt --all` applied to blood.rs (route_geometry line + runs.push). Verified by `fmt --check`.

---

**Total deviations:** 1 documented (premise failure, orchestrator-resolved) + 3 auto-fixed (2 blocking type/move errors, 1 formatting).
**Impact on plan:** The run-table deviation is the central, deliberately-documented change (premise was false). Auto-fixes were minor blocking compile errors handled inline. No scope creep; physiology contract and MODEL.md untouched.

## Issues Encountered

- Bench environment is contaminated (resident CUDA inference engine, load avg 4.00/5.21/5.67, ~18 GB RSS). Mitigated with adjacent in-session before/after pairs; latency figures treated as directional. `storage_bytes` is the deterministic, authoritative memory figure.
- RSS (VmHWM 17,056 -> 16,056 kB) dropped less than the deterministic storage reduction (-2.78 MB) because VmHWM is a whole-process high-water mark that includes the atlas fixture and criterion overhead; documented as approximate in the metrics doc.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Route storage is now ~251 KB (from 3.03 MB); total storage_bytes 4,426,712 B. Further memory phases can build on the run-table layout.
- The run-table advance semantics are pinned by tracer edge-case tests + model structural tests; future physics changes must keep `flow.wgsl` bindings 3/4 and the constant-sync literals in sync.
- No blockers. Capture parity and all gates green.

## Self-Check: PASSED

- Files verified present: blood.rs, flow.wgsl, renderer.rs, model.rs, tracer.rs, 02-METRICS-routes.md, 02-02-PLAN.md, 02-02-SUMMARY.md
- Commits verified in git log: 0f35158 (docs/plan), 7d9f5ac (feat/atomic source), 1602963 (docs/metrics)
- Working tree clean at HEAD

---
*Phase: 02-aggressive-safe-optimization*
*Completed: 2026-12-16*