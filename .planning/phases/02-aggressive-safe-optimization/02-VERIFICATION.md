---
phase: 02-aggressive-safe-optimization
verified: 2026-12-16T02:37:52Z
status: passed
score: 5/5 success criteria verified
overrides_applied: 0
re_verification: false
gaps: []
human_verification:
  - test: "Visual/render sanity of optimized meshes vs Phase 1 references"
    expected: "Rendered heart/cutaway/overview meshes look correct (no visual regression from reserve-driven geometry + run-table + memoization)"
    why_human: "Geometry is procedural; GPU-vs-CPU parity is checked numerically (0.001) and passed in wave 2, but visual appearance is human-reviewed. Supplementary, non-blocking."
---

# Phase 2: Aggressive Safe Optimization — Verification Report

**Phase Goal:** Measurable performance/memory improvements land on main with technical justification per change.
**Verified:** 2026-12-16T02:37:52Z
**Status:** PASSED
**Re-verification:** No — initial verification (no prior 02-VERIFICATION.md existed)
**HEAD verified:** c517674 (branch main; all commits LOCAL — 41 commits since baseline ff1059c; no remote push)

> **Adversarial stance applied.** SUMMARY.md claims were NOT trusted. Every success criterion was
> re-derived from the codebase: gates re-run fresh, diffs inspected, structures grepped, metrics
> arithmetic recomputed, commit hashes existence-checked. The negative-result wave (D-12) and the
> two documented deviations (route-storage premise, D-18 model.rs re-derivation) were adjudicated
> against the landed code, not the narrative.

---

## Goal Achievement

### Success Criteria (ROADMAP Phase 2 contract)

| # | Success Criterion | Verdict | Evidence |
|---|-------------------|---------|----------|
| 1 | Each optimization group committed with written justification + measured before/after | PASSED | 5 metrics docs committed (allocations, routes, memoization, parallel, release, phase-gate); each cites measured numbers traceable to real HEADs; arithmetic recomputed and consistent |
| 2 | No unsafe code introduced anywhere | PASSED | grep -rn 'unsafe' --include='*.rs' app anatomy simulation -> ONLY app/src/ui/mobile.rs:19 + app/src/lib.rs:63 (D-16 whitelist); git diff ff1059c..HEAD adds zero unsafe/FFI/asm to source (only prose in .planning docs) |
| 3 | Model tests (5.04 L/min, 120/80 mmHg) still pass unchanged | PASSED | git diff ff1059c..HEAD -- MODEL.md EMPTY (0 lines); units_and_calibration (5.04/120/80) passes; only the 2 D-18-named structural tests re-derived (pinning, not weakening) |
| 4 | Capture tests (GPU vs CPU) pass where run | PASSED (recorded) | 02-02-SUMMARY + 02-METRICS-routes record BOTH variants passing (default 1408x940 @28.85s; SMALL=1 PULSE_CPU=1 960x660 @26.60s), parity within 0.001. Not independently re-run (task allows; captures overwrite shared PNGs) |
| 5 | fmt/clippy/test gates green at phase end | PASSED (re-run fresh) | At HEAD c517674: fmt exit 0 / clippy exit 0 (zero warnings) / test exit 0 = 33 passed / 0 failed / 1 ignored |

**Score: 5/5 success criteria verified. Overall verdict: PASSED.**

### Observable Truths (goal-backward)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Reserve-driven allocation reduction landed (Blood::new geometry pre-pass + anatomy smooth/network_mesh/surface capacity) | VERIFIED | blood.rs:81-193 pre-pass + reserve; anatomy lib.rs with_capacity; mesh.rs reserve; commits 760db23, c30bc72 |
| 2 | Run-table route storage landed (Vec<Run{base,len}> + Vec<Route{first_run,run_count}>) | VERIFIED | blood.rs:36-67 structs + route_geometry + storage_bytes; flow.wgsl binding(3)=runs/binding(4)=routes; renderer.rs:278 runs buffer; commit 7d9f5ac |
| 3 | OnceLock memoization of GLB/JPEG decode landed | VERIFIED | exterior.rs:5,94-101 (8 OnceLock caches) + mesh_clone + decode_path/load; commit 0d0b51e |
| 4 | D-12 parallel advance resolved by measurement (REJECTED, negative result documented) | VERIFIED | simulation/benches/parallel_advance.rs exists; blood.rs/renderer.rs UNTOUCHED by adoption (no parallel code landed); 02-METRICS-parallel records -66% rejection; commit c4fb105 |
| 5 | DEP-01 audit + BUILD-01 strip=true landed | VERIFIED | 02-DEP-AUDIT.md (zero unused deps, rayon rejected); Cargo.toml [profile.release] strip=true ONLY; commit ed422e2 |
| 6 | CPU/GPU constant-sync + Cell::advance edge-case drift tests exist and pass | VERIFIED | simulation/tests/tracer.rs (5 tests, incl. wgsl_matches_rust_constants); all pass in test run |
| 7 | Physiology contract invariant (MODEL.md byte-identical; physiology assertions untouched) | VERIFIED | MODEL.md diff empty; units_and_calibration/valves/ecg/tracers pass unchanged |

### Required Artifacts (all exist, substantive, wired)

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| simulation/src/blood.rs | Run-table + reserve-driven geometry | VERIFIED | Run{base,len}, Route{first_run,run_count}, route_geometry, storage_bytes |
| anatomy/src/lib.rs + mesh.rs | Pre-computed capacity (smooth/network_mesh/surface) | VERIFIED | with_capacity + reserve; vertex cap exact 591,256 (over 0) |
| app/src/flow.wgsl | binding 3=runs, binding 4=routes, run-walk gather | VERIFIED | struct Run/Route + @binding(3)/(4) + segments[runs[r].base+o] |
| app/src/renderer.rs | Gpu::new binds runs+routes buffers | VERIFIED | runs/routes buffers at binding 3/4 |
| app/src/exterior.rs | OnceLock memoization | VERIFIED | 8 OnceLock statics + mesh_clone |
| simulation/tests/tracer.rs | Constant-sync + edge-case tests | VERIFIED | 5 tests, all pass |
| simulation/benches/{blood_init,cpu_particles,parallel_advance}.rs | Bench instruments | VERIFIED | all present |
| anatomy/benches/atlas_build.rs | hosts mesh_vessels fn | VERIFIED | present |
| app/benches/asset_decode.rs | memoization instrument | VERIFIED | present; Cargo.toml [[bench]] harness=false |
| 02-METRICS-*.md (6 docs) + 02-DEP-AUDIT.md | Justification + measured numbers | VERIFIED | all committed, internally consistent |

### Key Link Verification

| From | To | Via | Status |
|------|----|----|--------|
| tracer.rs | app/src/flow.wgsl | include_str! literal assertions | WIRED (wgsl_matches_rust_constants passes) |
| blood.rs | app/src/flow.wgsl | atomic contract edit (same commit 7d9f5ac) | WIRED |
| renderer.rs | app/src/capture.rs | assert_parity GPU-vs-CPU @0.001 | WIRED (recorded both variants pass) |
| renderer.rs | app/src/exterior.rs | Draw::prepare -> exterior::load (memoization behind call) | WIRED |
| Cargo.toml | target/release/pulse-atlas | strip=true profile | WIRED (strip=true only) |

### Data-Flow Trace (Level 4)

| Artifact | Data Source | Produces Real Data | Status |
|----------|-------------|--------------------|--------|
| blood_init bench | Blood::new(&Atlas::build()) | real geometry construction | FLOWING |
| asset_decode bench | exterior::decode_path (memoized) | real parse/decode | FLOWING |
| storage_bytes | deterministic len-based count | 4,426,712 B matches printed constant | FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| fmt gate | cargo fmt --all --check | exit 0 | PASS |
| clippy gate | cargo clippy --locked --workspace --all-targets -- -D warnings | exit 0, 0 warnings | PASS |
| test gate | cargo test --locked --workspace | exit 0, 33 passed/1 ignored | PASS |
| MODEL.md invariant | git diff ff1059c..HEAD -- MODEL.md | 0 lines (empty) | PASS |
| safety grep | grep -rn 'unsafe' --include='*.rs' app anatomy simulation | only 2 whitelisted sites | PASS |
| Cargo.lock --locked | git ls-files Cargo.lock + diff | committed; +1 line (criterion app dev-dep) | PASS |

### Metrics Internal Consistency (recomputed)

| Claim | Recomputed | Consistent |
|-------|-----------|------------|
| blood_init 5.7454->2.9995 ms | -47.8% | yes |
| storage 7,206,420->4,426,712 B | 4,175,680+240,928+10,104 = 4,426,712 | yes |
| route storage -91.7% | (3,030,740-251,032)/3,030,740 = 91.7% | yes |
| asset_decode -88.6/88.7% | (17.993-2.0195)/17.993 = 88.8% | yes (rounding variance <=0.2%, immaterial) |
| cpu throughput | 8,007,000/0.091926 ~ 87.1M cells/s | yes |
| blood throughput | 4,426,712/0.0029995 ~ 1.476 GB/s | yes |
| Peak RSS deltas | -6,652 / -5,640 / -1,784 kB | yes |

All six metrics docs trace to real HEADs (ff1059c baseline, a26f63d, 96b4e60, 7d9f5ac, 8238aaf, 0d0b51e, 7a77a5c, 5c8babb) — every referenced commit hash verified to exist via git cat-file -e. No invented baselines.

### Requirements Coverage

| Requirement | Source Plan | Status | Evidence |
|-------------|------------|--------|----------|
| PERF-02 | 02-01/03/04 | SATISFIED | Hot-path optimizations landed with measured before/after (blood_init -47.8%, asset_decode -88.7%); no test regressions |
| MEM-01 | 02-01/02/03 | SATISFIED | storage_bytes -38.6%, route storage -91.7%, vertex capacity -457,320 (0 reallocs); alloc-count limitation documented (GlobalAlloc needs unsafe, rejected D-08) |
| MEM-02 | 02-01/02 | SATISFIED | Peak RSS measured per bench process; reduced (blood_init -6,652 kB, cpu_particles -5,640 kB, atlas -1,784 kB); asset_decode +35,644 kB honest memoization cost |
| DEP-01 | 02-05 | SATISFIED | 02-DEP-AUDIT.md: zero unused deps with grep evidence; rayon non-adoption justified in writing |
| BUILD-01 | 02-05 | SATISFIED | strip=true kept (-5.22 MB, -6.5%); LTO thin/fat + codegen-units=1 each measured and rejected; dual-reported sizes |
| SAFETY-01 | all | SATISFIED | Zero new unsafe; grep whitelist-only; diff adds no unsafe/FFI/asm |
| VER-01 | all | SATISFIED | fmt/clippy/test green at phase end (re-run fresh at c517674) |

No ORPHANED requirements (all Phase-2 IDs claimed by plans and satisfied).

### Anti-Patterns Found

| File | Pattern | Severity | Impact |
|------|---------|----------|--------|
| (none) | TBD/FIXME/XXX/TODO/HACK/PLACEHOLDER/placeholder/coming-soon scan over all changed source files | — | ZERO debt markers (DEBT-SCAN-DONE, empty) |

No blockers, no stubs, no hollow props, no orphaned artifacts.

---

## Deviation Adjudications (verified, NOT fatal)

### D-1: Orchestrator manual execution of waves 3-5 (process deviation)
gsd-executor stalled twice on wave 3; orchestrator executed waves 3-5 manually. Documented in
02-03-SUMMARY.md ("orchestrator took over execution of this plan manually") and 02-04/02-05 SUMMARYs
("Rule-1 process deviation, executor unavailable"). Adjudication: process-only; the landed work
satisfies each plan regardless of who executed it — verified via code structures (OnceLock,
parallel_advance bench, DEP-AUDIT, strip=true) + green gates. Not fatal.

### D-2: Route-storage premise (~10 KB -> ~240 KB run-table)
The literal "~10 KB / 1,263 contiguous spans" premise was measurably FALSE (routes fragmented into
30,116 runs; a per-route (base,len) pair would index wrong geometry — silent semantic regression the
parity gates cannot catch). Adopted position-preserving run-table (~251 KB, -91.7%) instead.
Adjudication: justified by direct measurement, documented in 02-CONTEXT D-18 region + 02-02-PLAN
deviation_note + 02-02-SUMMARY + 02-METRICS-routes. The PLAN's must_haves were legitimately revised
(commit 0f35158 "revise plan to run-table design"), so the landed code satisfies the REVISED must-have
(~251 KB run-table). Achieves D-11 intent (real memory reduction + EXACT positions preserved under
parity gate). Not fatal. No override needed — the plan itself was revised, not silently deviated.

### D-3: D-18 model.rs structural re-derivation
Two structural interface tests (shared_segments_preserve_every_route, every_vessel_has_a_guide_on_a_
closed_particle_route) were re-derived in wave 2 because the run-table changed the pinned internal
route-slot representation. Verified: (a) MODEL.md byte-identical since ff1059c (diff empty);
(b) physiology assertion tests (units_and_calibration 5.04/120/80, valves, ecg, tracers) untouched in
the diff — the diff hunks touch ONLY the two D-18-named structural tests; (c) the re-derived tests still
pin the same geometry/route semantics (route_geometry walk + run-closure assertions = pinning new exact
behavior, NOT weakening). Both re-derived tests pass in the test run. Adjudication: D-18 (locked at
wave-2 checkpoint, recorded in 02-CONTEXT) governs; physiology contract intact. Not fatal.

### D-4: Phase-gate documents the model.rs diff deviation
02-METRICS-phase-gate.md section 2 explicitly records the deviation honestly ("the plan's literal wording
'diff must be EMPTY' predates D-18; the D-18 refinement governs"). Adjudication: transparent
documentation. Not fatal.

### D-5: D-12 parallel advance REJECTED (documented negative result)
Parallel CPU-fallback advance measured -66% SLOWER (per-frame thread-spawn overhead dominates). Both
D-12 adopt conditions failed. No adoption code landed (blood.rs/renderer.rs untouched); bench KEPT as
instrument. Adjudication: the plan explicitly allows "adopt OR documented negative result"; D-12 is
measure-first discipline honored. Not fatal — this is a correct outcome, not a gap.

---

## Human Verification Required (supplementary, non-blocking)

### 1. Visual/render sanity of optimized meshes
**Test:** Run capture tests, inspect target/*.png against Phase 1 references.
**Expected:** Rendered heart/cutaway/overview meshes look correct (no visual regression).
**Why human:** Geometry is procedural; GPU-vs-CPU parity is checked numerically (0.001) and PASSED in
wave 2, but visual appearance is human-reviewed. This is a SUPPLEMENTARY check from 02-VALIDATION.md —
the numeric correctness gates (capture parity + model tests) already passed, so it does not block the
phase goal. Recorded for completeness; orchestrator may inspect during Phase 3 final verification.

---

## Gaps Summary

No gaps. All 5 success criteria verified, all 7 requirements satisfied, all artifacts exist/
substantive/wired, all key links connected, zero debt markers, metrics internally consistent and
traceable to real commits. The phase goal — "Measurable performance/memory improvements land on main
with technical justification per change" — is achieved. All five optimization groups landed with
measured justification; the one negative result (D-12) is itself a justified, documented outcome.

Phase 2 ends ready for Phase 3 (final verification + report). The six-target measured comparison
table in 02-METRICS-phase-gate.md is the Phase 3 report input.

---
_Verified: 2026-12-16T02:37:52Z_
_Verifier: the agent (gsd-verifier)_
