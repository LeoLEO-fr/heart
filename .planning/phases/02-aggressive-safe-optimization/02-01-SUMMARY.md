---
phase: 02-aggressive-safe-optimization
plan: 01
subsystem: performance
tags: [rust, wgpu, allocation, reserve, criterion, benchmark, safety, nyquist]

# Dependency graph
requires:
  - phase: 01-foundation
    provides: clean Phase 1 baseline (blood_init 5.7454 ms, atlas_build 2.7096 ms, mesh_vessels 27.891 ms; RSS 19,848 / 74,908 kB; Segment bytes 7,206,420) and the committed Cargo.lock / gate suite
provides:
  - Reserve-driven geometry construction in Blood::new (exact build-loop-filter pre-pass)
  - Reserve-driven vertex/index construction in anatomy smooth() / network_mesh / surface()
  - CPU/GPU drift enforcement tests (simulation/tests/tracer.rs): constant-sync + Cell::advance edge cases
  - Filled phase validation map (02-VALIDATION.md, 14 canonical task IDs)
  - Allocation-metrics record (02-METRICS-allocations.md)
affects: [02-02 route-table restructuring, 02-04 parallel advance, phase-gate comparisons]

# Tech tracking
tech-stack:
  added: []
  patterns: [exact-capacity reserve pre-pass mirroring the build loop, single-upfront reserve_exact on accumulating mesh vec, read-only cross-crate include_str! constant-sync tests]

key-files:
  created: [simulation/tests/tracer.rs, .planning/phases/02-aggressive-safe-optimization/02-METRICS-allocations.md]
  modified: [simulation/src/blood.rs, anatomy/src/lib.rs, anatomy/src/mesh.rs, .planning/phases/02-aggressive-safe-optimization/02-VALIDATION.md]

key-decisions:
  - "Reserve routes in Blood::new deliberately NOT done — wholesale-replaced by 02-02 route-table restructuring (D-11); reserving here would be wasted work"
  - "tube() reserve relocated to a single-upfront reserve_exact in network_mesh — per-tube reserve on the accumulating mesh vec is pathological (measured O(n^2))"
  - "reserve_exact (not amortized reserve) for exact capacity on accumulating/geometry vecs"
  - "mesh_vessels reported as allocation win (MEM-01), not latency win — compute-bound, latency neutral"

patterns-established:
  - "Exact-capacity pre-pass: sum the identical filter/step expression the build loop uses, then reserve once — capacity only, zero value delta"
  - "Constant-sync tests read duplicated physics literals from both sides via include_str! and assert equality in the same commit scope (T-2-01)"

requirements-completed: [PERF-02, MEM-01, MEM-02, SAFETY-01, VER-01]

# Metrics
duration: ~60min
completed: 2026-12-16
---

# Phase 2 Plan 1: Reserve-Driven Allocation Reduction + CPU/GPU Drift Enforcement Summary

**Exact-capacity reserve pre-passes in Blood::new and anatomy (smooth/network_mesh/surface) cutting mesh vertex capacity from geometric 1,048,576 to exact 591,256, plus safe constant-sync + Cell::advance drift tests and a filled 14-row phase validation map**

## Performance

- **Duration:** ~60 min
- **Started:** 2026-12-15T23:50:00Z (est.)
- **Completed:** 2026-12-16T00:48:00Z
- **Tasks:** 3
- **Files modified:** 4 source + 2 planning docs

## Accomplishments
- Blood::new geometry reserve driven by the exact build-loop filter (`>= 0.00001` keep, first-occurrence rule) — blood_init median 5.4001 ms vs baseline 5.7454 ms (~-6%), Peak RSS 18,024 kB vs 19,848 kB, "Segment bytes: 7206420" unchanged
- anatomy smooth() pre-pass + network_mesh single-upfront reserve_exact + surface() grid reserve — vessels vertex capacity exact 591,256 (over=0) vs geometric 1,048,576 (-457,320 verts ~ -29 MB), zero vertex reallocs; atlas_build median 2.3661 ms vs documented 2.7096 ms (-12.7%)
- tracer.rs: constant-sync test pins every shared literal (64 workgroup, 0.26/0.055/0.19 clamp, 137 stride, 0.68 fill, 0.618034 golden, 38/26 speeds) between blood.rs and flow.wgsl; 4 Cell::advance edge-case tests pin current semantics
- 02-VALIDATION.md filled with all 14 canonical task IDs; wave_0_complete: true, nyquist_compliant left false (verifier owns sign-off)

## Task Commits

Each task was committed atomically:

1. **Task 1: Reserve-driven geometry construction in Blood::new** — `760db23` (perf)
2. **Task 2: Reserve-driven vertex/index construction in anatomy smooth()/network_mesh/surface()** — `c30bc72` (perf)
3. **Task 3: CPU/GPU drift enforcement tests + phase validation map** — `f8fe821` (test)

**Plan metadata:** pending (docs: complete plan)

## Files Created/Modified
- `simulation/src/blood.rs` — Blood::new geometry reserve pre-pass (exact filter mirror); routes deliberately not reserved
- `anatomy/src/lib.rs` — smooth() Vec::with_capacity via exact per-segment sum pre-pass
- `anatomy/src/mesh.rs` — network_mesh single-upfront reserve_exact of exact total tube capacity; surface() grid reserve_exact
- `simulation/tests/tracer.rs` — NEW: constant-sync (include_str! of flow.wgsl + blood.rs + renderer.rs) + 4 Cell::advance edge-case tests
- `.planning/.../02-METRICS-allocations.md` — NEW: before/after medians, capacity audit, environment-contamination note
- `.planning/.../02-VALIDATION.md` — filled 14-row per-task map, wave_0_complete: true

## Decisions Made
- **Routes NOT reserved in Blood::new** — the 757,685-entry routes vec is wholesale-replaced by 02-02's route-table restructuring (D-11); reserving here is wasted work (plan directive honored).
- **tube() reserve relocated to network_mesh** — measured per-tube reserve is pathological on the accumulating mesh vec (see Deviations). Single-upfront reserve_exact gives exact capacity + zero reallocs.
- **reserve_exact over amortized reserve** — exact capacity avoids compounding; justified by realloc-count experiment.
- **mesh_vessels = allocation win, not latency win** — compute-bound (per-vertex trig/normalize + bridge hull); honest reporting per T-2-03.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1/2 — Measured] `--bench mesh_vessels` target does not exist; mesh_vessels is a bench function inside the `atlas_build` target**
- **Found during:** Task 2 measurement
- **Issue:** The plan's literal command `cargo bench --bench mesh_vessels` is invalid — there is no separate `--bench mesh_vessels` target. `mesh_vessels` is a bench *function* hosted in the same process as `atlas_build` (`anatomy/benches/atlas_build.rs`).
- **Fix:** Used `cargo bench --workspace --locked --bench atlas_build`, which emits both `atlas_build` and `mesh_vessels` medians in one run.
- **Files modified:** measurement protocol only (no source change)
- **Verification:** both medians transcribed from the atlas_build bench stdout
- **Committed in:** c30bc72 (documented in 02-METRICS-allocations.md)

**2. [Rule 1/2 — Measured] tube() per-tube reserve is pathological; relocated to single-upfront network_mesh reserve**
- **Found during:** Task 2 measurement
- **Issue:** The plan's literal wording reserves inside `tube()` before its push loops. Measured, that is pathological on the *accumulating* mesh vec: `reserve_exact` per tube → one realloc per tube call, each copying the growing vec → **O(n^2) copying** (mesh_vessels **494–515 ms ~ 10x slower**, Peak RSS **115 MB**); amortized `reserve` per tube → compounds to **~2x capacity** (cap 1,171,456 vs baseline 1,048,576) → RSS regression (86 MB), no latency gain.
- **Fix:** Landed the reserve-driven construction as a **single-upfront `reserve_exact` of the exact total capacity in `network_mesh`** (pre-computed with the SAME ring/step selection as tube()). `tube()` builds with capacity supplied by network_mesh; `surface()` keeps its own exact grid reserve. A standalone realloc-count experiment (300 simulated tubes) confirmed: per-tube reserve_exact = 300 reallocs; single upfront = 0 reallocs; no reserve = 10 reallocs.
- **Files modified:** anatomy/src/mesh.rs
- **Verification:** capacity audit — vessels vertices len/cap 591,256/591,256 (over=0) vs baseline 591,256/1,048,576; heart 25,952/25,952 exact; mesh_vessels latency back to ~47.7 ms
- **Committed in:** c30bc72

---

**Total deviations:** 2 auto-fixed (both Rule 1/2, measured & justified)
**Impact on plan:** Both necessary for correctness (avoiding a 10x regression and an invalid bench command). The must-have intent ("build vertex/index vectors with pre-computed capacity instead of push-growth") is satisfied. No scope creep.

## Issues Encountered
- **Environment contamination (honest-reporting note, T-2-03):** A resident CUDA LLM inference engine (the `strata --serve` process powering this session, ~18 GB RSS, load avg ~5 on 12 cores) was found on the machine during Task 2. Re-measuring the BASELINE code (git-identical to Phase 1 HEAD) in this loaded environment gave blood_init 6.76 ms and mesh_vessels 42.9–47.7 ms — **NOT reproducible against the documented baseline** (5.7454 / 27.891 ms); only atlas_build (2.7096 ms) is reproducible. To stay honest, Task 2 before/after are measured as an **adjacent in-session pair** (baseline code, then changed code, minutes apart, same load window) rather than against the documented baseline alone. Documented in 02-METRICS-allocations.md.
- **Criterion `change:` lines are not authoritative** — they compare against the gitignored stored `target/criterion` baseline; only absolute stdout medians were transcribed (T-2-03).

## Known Stubs
None — all reserves are wired to real measured capacity; no placeholder/empty data flows to any rendering path.

## Threat Flags
None — no new network endpoints, auth paths, file access, or schema changes at trust boundaries. Changes are capacity-only (no value/literal/threshold altered: stride 137, speeds 38/26, fill 0.68, golden 0.618034, clamp 0.26/0.055/0.19, filter `length < 0.00001` all unchanged).

## User Setup Required
None — no external service configuration required.

## Next Phase Readiness
- Wave 1 (02-01) complete with clean atomic commits; 02-02 (route-table restructuring, D-11) can build on the reserved Blood::new geometry.
- The constant-sync test (tracer.rs) is the enforcement hook 02-02's atomic blood.rs + flow.wgsl + renderer.rs edit must keep green.
- **Caveat for later waves:** the measurement environment is contaminated by the resident inference engine; Phase-gate comparisons in 02-05 must record rustflags + env metadata (D-17) and state the comparability caveat.

---
*Phase: 02-aggressive-safe-optimization*
*Completed: 2026-12-16*

## Self-Check: PASSED

- Files: simulation/tests/tracer.rs, 02-METRICS-allocations.md, 02-01-SUMMARY.md, 02-VALIDATION.md, blood.rs, lib.rs, mesh.rs — all FOUND
- Commits: 760db23, c30bc72, f8fe821 — all FOUND
- MODEL.md + simulation/tests/model.rs byte-identical (git diff HEAD empty)
- unsafe grep: only app/src/ui/mobile.rs:19 + app/src/lib.rs:63 (D-16 whitelist, untouched)
