---
phase: 01-measurement-baseline
plan: 01
subsystem: testing
tags: [criterion, benchmark, perf, memory, procfs, safe-rust]

# Dependency graph
requires: []
provides:
  - "Criterion bench harness for simulation (blood_init, cpu_particles) and anatomy (atlas_build, mesh_vessels) hot paths"
  - "Safe peak-RSS (VmHWM) + resident-statm sampling helpers shared by all bench targets"
  - "criterion 0.8 dev-dep (default-features=false, cargo_bench_support only) in simulation + anatomy with committed Cargo.lock"
affects: [01-02 baseline capture, perf optimization phases]

# Tech tracking
tech-stack:
  added: ["criterion 0.8 (dev-dep, minimal features)"]
  patterns: ["#[path] shared bench helper module per crate", "VmHWM/statm procfs parsing returning Option (never panics)", "ResidentSampler background thread with AtomicBool/AtomicU64"]

key-files:
  created:
    - simulation/benches/common.rs
    - simulation/benches/blood_init.rs
    - simulation/benches/cpu_particles.rs
    - anatomy/benches/common.rs
    - anatomy/benches/atlas_build.rs
  modified:
    - simulation/Cargo.toml
    - anatomy/Cargo.toml
    - Cargo.lock

key-decisions:
  - "criterion added with default-features=false, features=[cargo_bench_support] per D-10; production dep graphs untouched"
  - "Memory metrics via safe procfs parsing (VmHWM peak + statm sampler thread) per D-08; counting-GlobalAlloc rejected"
  - "anatomy/benches/common.rs deliberately duplicates ~30 lines of helpers to keep anatomy independent of simulation"
  - "realistic_vessels NOT timed in baseline (suite kept small; noted for baseline doc config section)"

patterns-established:
  - "Bench fixtures (Atlas, Blood) built ONCE outside timed regions; workload constants mirror performance.rs (600 frames, 1/60 s)"
  - "Every bench target prints 'Peak RSS (VmHWM): {n} kB' plus resident-sampler max; workload constants (Segment bytes, Cells) printed for 01-02 throughput derivation"

requirements-completed: [PERF-01, MEM-02]

# Metrics
duration: 8min
completed: 2026-12-15
---

# Phase 1 Plan 01: Criterion Bench Harness Summary

**Criterion harness for the three Phase 1 hot paths — Blood::new init (~5.7 ms), 600-frame CPU particle advance (~91.6 ms), Atlas build (~2.7 ms) + vessel mesh (~29.3 ms) — with safe VmHWM/statm peak-memory reporting**

## Performance

- **Duration:** 8 min
- **Started:** 2026-12-15T22:41:25Z
- **Completed:** 2026-12-15T22:49:00.226Z
- **Tasks:** 3
- **Files modified:** 8

## Accomplishments
- Three Criterion bench targets compile and run green via "cargo bench --workspace --locked": blood_init, cpu_particles (simulation), atlas_build + mesh_vessels (anatomy)
- Safe memory metrics from every target: VmHWM peak RSS parse ("Peak RSS (VmHWM): {n} kB") + ResidentSampler statm thread max — zero unsafe code anywhere in benches (D-08/SAFETY-01 gate: grep empty)
- Workload constants printed for plan 01-02 throughput derivation: Segment bytes 7,206,420; Cells 13,345
- criterion 0.8 dev-dep committed with Cargo.lock in the same commit, justified in writing (DEP rule, D-10)
- Physiology contract untouched: performance.rs, MODEL.md, simulation/tests/model.rs byte-identical; 28 tests + 1 ignored still pass

## Task Commits

Each task was committed atomically:

1. **Task 1: Wire criterion dev-dependency and bench targets in both crates** - a7ceb6b (feat)
2. **Task 2: Implement simulation benches — blood_init and cpu_particles with safe memory helpers** - 0e45dca (feat)
3. **Task 3: Implement anatomy bench — atlas_build (graph + mesh construction)** - 0ef5dd7 (feat)

**Plan metadata:** pending (docs: complete plan — SUMMARY.md commit)

## Files Created/Modified
- simulation/Cargo.toml — criterion dev-dep (minimal features) + [[bench]] wiring (blood_init, cpu_particles, harness=false)
- anatomy/Cargo.toml — criterion dev-dep + [[bench]] wiring (atlas_build, harness=false)
- Cargo.lock — criterion 0.8.2 resolved, committed with the Cargo.toml changes
- simulation/benches/common.rs — peak_rss_kib (VmHWM), resident_kib_sample (statm), ResidentSampler thread, PARTICLE_FRAMES/TICK_DT constants
- simulation/benches/blood_init.rs — Blood::new(&atlas) timed, fixture built once; prints Segment bytes + sampler max + Peak RSS
- simulation/benches/cpu_particles.rs — 600 frames of Sim::tick + Cell::advance over all seeds; prints Cells + sampler max + Peak RSS
- anatomy/benches/common.rs — same safe helpers (deliberate duplication, anatomy stays independent of simulation)
- anatomy/benches/atlas_build.rs — atlas_build + mesh_vessels (detail=true) timed; prints sampler max + Peak RSS

## Measured Baseline (fast-run, sample-size 10 — 01-02 will record the canonical numbers)

| Bench | Median time |
|-------|-------------|
| blood_init/Blood::new | ~5.70 ms |
| cpu_particles/600_frames | ~91.60 ms |
| atlas_build | ~2.70 ms |
| mesh_vessels (detail=true) | ~29.30 ms |

Peak RSS observed: simulation targets ~20-26 MB; anatomy target ~74.5 MB (VmHWM).

## Decisions Made
- criterion with default-features = false, features = ["cargo_bench_support"] per D-10 — avoids rayon/plotters/gnuplot chain; CI does not run benches
- Safe procfs-only memory metrics per D-08 (counting-GlobalAlloc rejected: trait requires unsafe impl)
- anatomy helper duplication kept deliberate (~30 lines) to avoid a cross-crate dev-dep hack
- realistic_vessels not timed in baseline — suite kept small per plan

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Cargo.lock update required an unlocked first pass**
- **Found during:** Task 1
- **Issue:** Plan action said to run "cargo bench --workspace --locked --no-run" to update Cargo.lock, but --locked refuses lockfile drift and cannot update it.
- **Fix:** Ran "cargo bench --workspace --no-run" (unlocked) to resolve criterion and update Cargo.lock, then verified "cargo bench --workspace --locked --no-run" exits 0.
- **Files modified:** Cargo.lock
- **Verification:** grep -c 'name = "criterion"' Cargo.lock outputs 1; committed in the same commit as the Cargo.toml changes.
- **Committed in:** a7ceb6b

**2. [Rule 3 - Blocking] black_box(&cells) returned a reference to a captured variable**
- **Found during:** Task 2 (cpu_particles bench compile)
- **Issue:** rustc error "captured variable cannot escape FnMut closure body" — the bench closure returned a borrow of cells.
- **Fix:** Black-boxed the pointer instead: black_box(cells.as_ptr()) (Copy, no escape); the loop still mutates persistent cell state so it cannot be eliminated.
- **Files modified:** simulation/benches/cpu_particles.rs
- **Verification:** clippy -D warnings clean; bench runs green (91.6 ms median).
- **Committed in:** 0e45dca

**3. [Rule 1 - Bug] Doc comment contained the literal word "unsafe", breaking the D-08 grep gate**
- **Found during:** Task 2 acceptance check grep -rn unsafe simulation/benches
- **Issue:** A comment in common.rs mentioned the counting-GlobalAlloc rejection using the word "unsafe" — the gate requires zero occurrences of the word in bench code.
- **Fix:** Reworded the comment ("implementing that trait is not possible in safe Rust (D-08)").
- **Files modified:** simulation/benches/common.rs
- **Verification:** grep exits 1 (no matches) in both bench directories.
- **Committed in:** 0e45dca

---

**Total deviations:** 3 auto-fixed (2 blocking, 1 bug)
**Impact on plan:** All necessary for compilation/gate compliance. No scope creep; production deps, physiology contract, and performance.rs untouched.

## Issues Encountered
- Criterion 0.8 CLI flag is --sample-size, not --sample-count (RESEARCH assumption A3 anticipated this). Targeted verification runs used --sample-size 10 --warm-up-time 1 --measurement-time 2; the final acceptance run used Criterion defaults (100 samples, 3 s warm-up, 5 s measurement) — all four bench functions green.
- "cargo bench -p <crate>" also runs the crate's default lib bench target, which rejects Criterion flags; targeted runs used --bench <name> filters. Full-suite "cargo bench --workspace --locked" (defaults) exits 0 and shows both simulation AND anatomy crates (pitfall 1 check).

## Threat Flags

| Flag | File | Description |
|------|------|-------------|
| threat_flag: procfs-parse | simulation/benches/common.rs, anatomy/benches/common.rs | Runtime parsing of kernel procfs text (/proc/self/status, /proc/self/statm) — defensive Option-returning parsing per T-1-02 mitigation; already in plan threat model |

## Known Stubs
None — all three bench targets contain real workloads mirroring performance.rs; no placeholder values flow anywhere.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Plan 01-02 can now record canonical baseline numbers from target/criterion/ + the printed workload constants (Segment bytes, Cells) into .planning/baselines/ (D-09).
- Throughput derivations (bytes/sec, cells/sec) are intentionally NOT computed here — 01-02's job.
- No blockers. Gates green: fmt, clippy -D warnings (--all-targets, --workspace), 28 tests + 1 ignored.

## Self-Check: PASSED

All 6 created/modified files verified present; all 3 task commits (a7ceb6b, 0e45dca, 0ef5dd7) verified in git log.

---
*Phase: 01-measurement-baseline*
*Completed: 2026-12-15*
