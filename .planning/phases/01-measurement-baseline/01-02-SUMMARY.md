---
phase: 01-measurement-baseline
plan: 02
subsystem: testing
tags: [baseline, criterion, benchmark, perf, memory, ver-01, procfs, safe-rust]

# Dependency graph
requires:
  - phase: 01-01
    provides: Criterion bench harness (blood_init, cpu_particles, atlas_build, mesh_vessels) + safe VmHWM/statm peak-memory helpers
provides:
  - "Committed baseline artifact .planning/baselines/phase1-baseline.md with Criterion medians, derived throughput, Peak RSS, clean-build time, binary size, env metadata, and VER-01 gate results on HEAD ff1059c"
  - "Filled 01-VALIDATION.md per-task map (all 6 tasks green, nyquist_compliant true)"
affects: [Phase 2 optimization before/after comparison, perf tuning, memory reduction]

# Tech tracking
tech-stack:
  added: []
  patterns: ["Baseline numbers transcribed verbatim from gitignored scratch captures into a committed doc (D-09)", "Derived throughput shown as recomputable arithmetic from printed workload constants", "Gates re-run fresh on execution-time HEAD (pitfall 7)"]

key-files:
  created:
    - .planning/baselines/phase1-baseline.md
  modified:
    - .planning/phases/01-measurement-baseline/01-VALIDATION.md

key-decisions:
  - "Criterion median recorded as the middle value of the printed [CI_lower, median, CI_upper] triple"
  - "anatomy bench binary hosts atlas_build + mesh_vessels in one process, so its VmHWM (74,908 kB) is the combined peak across both workloads"
  - "counting-GlobalAlloc allocation counting REJECTED per D-08 (unsafe impl forbidden); exact allocation counts deferred to Phase 2 MEM-01 tooling"
  - "STATE.md and ROADMAP.md intentionally NOT written by this executor — orchestrator owns those writes (mission constraint)"

patterns-established:
  - "Baseline doc is the authoritative record because target/criterion/ is gitignored (D-09)"
  - "Smoke benches use --bench <name> filters per crate to avoid the libtest lib-bench target rejecting Criterion flags"

requirements-completed: [PERF-01, MEM-02, VER-01]

# Metrics
duration: 9min
completed: 2026-12-16
---

# Phase 1 Plan 02: Measurement Baseline Summary

**Recorded Criterion baseline (blood_init 5.75 ms, cpu_particles 93.6 ms, atlas_build 2.71 ms, mesh_vessels 27.9 ms), derived throughput, per-workload Peak RSS, 60.55 s clean build, 79.9 MB binary, and green fmt/clippy/test gates on execution-time HEAD ff1059c — committed to .planning/baselines/phase1-baseline.md**

## Performance

- **Duration:** 9 min
- **Started:** 2026-12-15T22:53:57Z
- **Completed:** 2026-12-15T23:02:40Z (UTC) / 2026-12-16 02:02 MSK (local)
- **Tasks:** 3
- **Files modified:** 2 (baseline doc created, VALIDATION.md updated)

## Accomplishments

- VER-01 satisfied on the authoritative execution-time HEAD `ff1059c` (full `ff1059cc97522b6e3a7a290521f044c985ac8b77`): fmt exit 0, clippy exit 0 (-D warnings, --all-targets, --workspace, --locked), test exit 0 with 28 passed / 0 failed / 1 ignored — fresh evidence, not the stale e1947f0 record (pitfall 7)
- Full statistical Criterion run (phase-gate, minutes) green for all four hot paths; medians + CIs recorded, both simulation AND anatomy crates represented (pitfall 1 check passed)
- All four D-03 metric classes measured with real command output: benchmark latency, binary size (79,855,568 B / 76.15 MiB, `not stripped`), clean-build wall time (60.55 s from a full `cargo clean` wipe), Peak RSS per workload (VmHWM)
- Derived throughput computed arithmetically from printed constants: cpu_particles ≈ 85,553,098 cell-advances/s; blood_init ≈ 1,254,293,869 bytes/s
- Committed baseline artifact under `.planning/baselines/` (D-09) with the full D-05 environment metadata block; VALIDATION.md per-task map filled (all 6 tasks ✅ green, `nyquist_compliant: true`)
- Physiology contract untouched (D-07): MODEL.md and simulation/tests/model.rs byte-identical (`git diff HEAD` empty)

## Recorded Baseline Numbers

| Metric | Value |
|--------|-------|
| blood_init/Blood::new median | 5.7454 ms [5.7247, 5.7673] |
| cpu_particles/600_frames median | 93.591 ms [93.139, 94.063] |
| atlas_build median | 2.7096 ms [2.7032, 2.7171] |
| mesh_vessels (detail=true) median | 27.891 ms [27.846, 27.942] |
| cpu_particles throughput | ≈ 85,553,098 cells/s |
| blood_init throughput | ≈ 1,254,293,869 bytes/s |
| Peak RSS blood_init | 19,848 kB |
| Peak RSS cpu_particles | 24,488 kB |
| Peak RSS atlas_build+mesh_vessels | 74,908 kB |
| Clean-build wall time | 60.55 s (60,550 ms) |
| Binary size | 79,855,568 bytes (76.15 MiB), not stripped |
| Gates on HEAD ff1059c | fmt 0 / clippy 0 / test 0 (28 passed, 1 ignored) |

## Task Commits

Tasks 1 and 2 are measurement-only and modify **no tracked files** (Task 1 is a read-only gate run; Task 2's stdout captures live in gitignored `target/baseline-capture/`), so they produce no per-task commit — consistent with the plan's `files: none` for both. Task 3 carries the committed artifacts:

1. **Task 1: Re-run fmt/clippy/test gates on execution-time HEAD (VER-01)** — no commit (read-only; results feed Task 3)
2. **Task 2: Execute measurement runs (benches, clean build, binary size, env metadata)** — no commit (scratch captures gitignored)
3. **Task 3: Write and commit baseline artifact; update VALIDATION.md** - `5ab882d` (docs)

**Plan metadata:** pending (docs: complete plan — SUMMARY.md commit)

## Files Created/Modified

- `.planning/baselines/phase1-baseline.md` — canonical committed baseline (D-09): env metadata block, latency table, derived throughput, Peak RSS, allocation approximation, build time/binary size, gate results, reproducibility protocol
- `.planning/phases/01-measurement-baseline/01-VALIDATION.md` — per-task map filled (01-01-1..3, 01-02-1..3 all ✅ green), Wave 0 marked covered, `nyquist_compliant: true`, sign-off approved

## Decisions Made

- Criterion median = middle value of the printed `[CI_lower, median, CI_upper]` triple (verified against the `change` lines)
- anatomy bench binary hosts both atlas_build and mesh_vessels in one process → single combined VmHWM (74,908 kB)
- counting-GlobalAlloc REJECTED per D-08 (unsafe impl forbidden); exact allocation counts deferred to Phase 2 MEM-01
- STATE.md / ROADMAP.md left to the orchestrator (executor constraint, objective + memory m512)

## Deviations from Plan

**1. [Constraint-driven] STATE.md not updated**
- **Found during:** Task 3
- **Issue:** Plan Task 3 instructs updating `.planning/STATE.md` Baseline section + Phase 1 progress, but the orchestrator objective and memory m512 assign STATE.md/ROADMAP.md writes to the orchestrator.
- **Fix:** Left STATE.md and ROADMAP.md untouched; the baseline numbers and gate results are fully recorded in the committed baseline doc and VALIDATION.md for the orchestrator to consume.
- **Files modified:** none (STATE.md/ROADMAP.md deliberately not written)
- **Verification:** `git status` shows no STATE.md/ROADMAP.md changes.
- **Committed in:** n/a (intentionally not written)

**Total deviations:** 1 constraint-driven adjustment (STATE.md/ROADMAP.md deferred to orchestrator)
**Impact on plan:** No loss of measured evidence — all baseline numbers and gate results are committed. Orchestrator must still update STATE.md/ROADMAP.md position + progress.

## Issues Encountered

- `cargo bench --workspace --locked -- --sample-size 10` fails because workspace-wide bench also runs each crate's libtest lib-bench target, which rejects Criterion flags. Resolved by running smoke benches with `--bench <name>` filters per crate (the known pitfall documented in 01-01-SUMMARY). The full run `cargo bench --workspace --locked` (no flags) works and shows both crates.
- Criterion 0.8 flag is `--sample-size`, not `--sample-count`; corrected these references in VALIDATION.md (01-01 deviation confirmed).
- Criterion printed a "change/outliers" comparison against its stored prior baseline (the smoke run in `target/criterion/`); noted in the baseline doc that these are not baseline metrics.

## Threat Flags

None new. The baseline doc contains only toolchain/hardware metadata and local benchmark numbers (T-2-04 accepted); numbers transcribed verbatim from captured stdout (T-2-01), gates re-run on fresh HEAD (T-2-02), runs sequential/isolated (T-2-03). No package installs (T-2-SC N/A).

## Known Stubs

None — the baseline doc contains only measured values; no placeholder text or empty data sources.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Phase 1 measurement baseline is complete and committed; ready for `/gsd-verifier` on Phase 1, then Phase 2 optimization with before/after comparison against `.planning/baselines/phase1-baseline.md`.
- Orchestrator still needs to update STATE.md (position/progress/baseline section) and ROADMAP.md (plan progress) — those writes are orchestrator-owned.
- No blockers. Gates green; physiology contract intact.

## Self-Check: PASSED

- `.planning/baselines/phase1-baseline.md` exists and is committed (5ab882d); contains "Peak RSS" (grep count 2), numeric build time (60.55 s) and binary size (79,855,568 B), all four medians, throughput arithmetic.
- `.planning/phases/01-measurement-baseline/01-VALIDATION.md` updated with 6 green task rows + `nyquist_compliant: true`.
- Commit `5ab882d` verified in git log.

---
*Phase: 01-measurement-baseline*
*Completed: 2026-12-16*