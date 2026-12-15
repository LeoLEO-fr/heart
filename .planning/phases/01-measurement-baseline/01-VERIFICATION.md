---
phase: 01-measurement-baseline
verified: 2026-12-15T23:15:50Z
status: passed
score: 10/10 must-haves verified
overrides_applied: 0
---

# Phase 1: Measurement Baseline — Verification Report

**Phase Goal:** Reproducible measurements exist so later optimization claims are verifiable, not invented.
**Verified:** 2026-12-15T23:15:50Z
**Status:** passed
**Re-verification:** No — initial verification (no previous VERIFICATION.md)

## Goal Achievement

### Observable Truths

Roadmap Success Criteria (contract) merged with PLAN frontmatter must_haves:

| # | Truth | Source | Status | Evidence |
|---|-------|--------|--------|----------|
| 1 | Criterion benchmarks cover simulation integration and anatomy graph/mesh hot paths and run green | ROADMAP SC1 + 01-01 T1 | VERIFIED | Re-ran all four functions just now: cargo bench --workspace --locked --bench <name> -- --sample-size 10 exits 0 for blood_init, cpu_particles, atlas_build, mesh_vessels. Workloads mirror performance.rs (fixture Atlas built once, 600 frames, dt=1/60, black_box). Printed constants match the baseline doc exactly (Segment bytes 7206420, Cells 13345). |
| 2 | Baseline numbers recorded: benchmark latency, binary size, build time, peak RSS | ROADMAP SC2 + 01-02 truths | VERIFIED | .planning/baselines/phase1-baseline.md (committed, 5ab882d): latency table (5.7454 / 93.591 / 2.7096 / 27.891 ms with CIs), binary size 79,855,568 B (not stripped), clean-build 60.55 s, Peak RSS table (19,848 / 24,488 / 74,908 kB). All numeric, no placeholders. |
| 3 | Environment metadata recorded (rustc version, target, profile, hardware) | ROADMAP SC3 + 01-02 | VERIFIED | Baseline section 1: rustc 1.99.1 (58cf8f9c3), cargo 1.99.1, x86_64-unknown-linux-gnu, kernel 7.3.8-arch1-1, 12 cores, 32,746,572 kB RAM, RTX 3060 (GA106) + Vulkan ICD, release stock profile, benchmark config, measurement date, HEAD ff1059c, Cargo.lock committed with criterion 0.8.2. Live rustc -V confirms 1.99.1. |
| 4 | fmt/clippy/test gates green on the synchronized HEAD before any optimization commits | ROADMAP SC4 + 01-02 T1 | VERIFIED | Recorded green on execution-time HEAD ff1059c. Verifier re-ran fresh on current HEAD efaf607 (docs-only commits since ff1059c; no optimization commits exist): fmt exit 0, clippy exit 0 with zero warnings/errors, test exit 0 with 28 passed / 0 failed / 1 ignored — matches the recorded summary exactly. |
| 5 | Every bench target prints a peak-RSS line parsed from /proc/self/status VmHWM | 01-01 T2 | VERIFIED | common::print_peak_rss() in both crates; re-run stdout shows Peak RSS (VmHWM): 20056 kB (blood_init), 25668 kB (cpu_particles), and the anatomy target prints it too. Parser is defensive (Option, never panics). |
| 6 | Every bench target prints resident-memory figure from /proc/self/statm sampling | 01-01 T3 | VERIFIED | ResidentSampler thread (std-only, AtomicBool/AtomicU64, 10 ms poll); re-run prints Resident sampler max: 18152 / 25896 KiB. No counting-GlobalAlloc (rejected per D-08). |
| 7 | Zero occurrences of the word unsafe in simulation/benches/ and anatomy/benches/ | 01-01 T5 (SAFETY-01, D-08) | VERIFIED | grep -rn unsafe simulation/benches anatomy/benches -> empty. All bench code std-only safe Rust. |
| 8 | Bench code passes clippy --locked --workspace --all-targets -D warnings with zero warnings | 01-01 T4 | VERIFIED | Re-ran: exit 0, zero warning/error lines; bench targets included via --all-targets. |
| 9 | Derived throughput computed arithmetically from medians + printed constants — never invented | 01-02 T5 | VERIFIED | Baseline section 3 shows recomputable arithmetic; verifier recomputed independently: (13345 x 600) / 0.093591 = 85,553,098 cells/s; 7,206,420 / 0.0057454 = 1,254,293,869 bytes/s. Both match. |
| 10 | Physiology contract untouched: MODEL.md, simulation/tests/model.rs, performance.rs byte-identical | 01-01/01-02 verification blocks (D-01/D-07/D-11) | VERIFIED | git diff HEAD on all three files: 0 bytes. git log a7ceb6b~1..HEAD touching them: 0 commits. Model assertions (5.04 L/min, 120/80 mmHg) still in the 28 passing tests. |

**Score:** 10/10 truths verified

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| simulation/benches/blood_init.rs | Criterion bench of Blood::new | EXISTS + SUBSTANTIVE + WIRED | Real workload: fixture Atlas once, b.iter with black_box(Blood::new(&atlas)); prints Segment bytes / sampler max / Peak RSS; criterion_main! present |
| simulation/benches/cpu_particles.rs | 600-frame Cell::advance bench | EXISTS + SUBSTANTIVE + WIRED | 600-frame loop mirroring performance.rs over all seeds; prints Cells; criterion_main! present |
| anatomy/benches/atlas_build.rs | Atlas::build + Mesh::vessels bench | EXISTS + SUBSTANTIVE + WIRED | Both functions timed (mesh detail=true); fixture once; prints sampler max / Peak RSS |
| simulation/benches/common.rs | VmHWM parser + statm sampler + constants | EXISTS + SUBSTANTIVE + WIRED | peak_rss_kib, resident_kib_sample, ResidentSampler, PARTICLE_FRAMES=600, TICK_DT=1/60; imported via #[path] attribute by both sim benches |
| anatomy/benches/common.rs | Same helpers (deliberate duplication) | EXISTS + SUBSTANTIVE + WIRED | Duplication intent commented; imported by atlas_build.rs |
| simulation/Cargo.toml | criterion 0.8 dev-dep + [[bench]] wiring | EXISTS + SUBSTANTIVE | cargo_bench_support only, written justification; blood_init + cpu_particles harness=false |
| anatomy/Cargo.toml | criterion dev-dep + [[bench]] | EXISTS + SUBSTANTIVE | atlas_build harness=false; same justification |
| Cargo.lock | criterion 0.8.2 committed | VERIFIED | Lock entry present (name = "criterion", version = "0.8.2"); committed with a7ceb6b |
| .planning/baselines/phase1-baseline.md | Committed baseline record | EXISTS + SUBSTANTIVE + COMMITTED | All 8 sections filled with numeric values; committed (5ab882d); git ls-files confirms tracked |
| .planning/STATE.md | Baseline section updated | ORPHANED (intentional, orchestrator-owned) | Executor deliberately skipped per orchestrator-ownership constraint; orchestrator commit 0f089d7 ("phase 1 executed — orchestrator state writes") covers it. Not a phase-goal blocker: all numbers live in the committed baseline doc. |
| 01-VALIDATION.md | Filled per-task map | EXISTS + SUBSTANTIVE | All 6 task rows (01-01-1..3, 01-02-1..3) green with automated cargo commands; nyquist_compliant: true; committed |

**Artifacts:** 10/11 fully verified (STATE.md deferred to orchestrator by explicit constraint — recorded, not a gap)

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|----|--------|---------|
| blood_init.rs | simulation::blood::Blood::new | timed closure + black_box | WIRED | use simulation::blood::Blood; timed region calls Blood::new(&atlas); re-run produced a real median (6.68 ms smoke) |
| cpu_particles.rs | Cell::advance | 600-frame loop | WIRED | use simulation::Sim + cell.advance(&blood.segments, flow) per frame; Cells: 13345 printed |
| atlas_build.rs | Atlas::build + Mesh::vessels | timed closures | WIRED | Both functions timed; atlas_build smoke median 2.73 ms (baseline 2.71 ms — consistent) |
| Cargo.lock | criterion 0.8.2 | committed lock | WIRED | Lock entry present and committed in a7ceb6b |
| phase1-baseline.md | target/criterion raw output | transcription of medians | WIRED | Medians + CIs recorded; smoke re-run values land in the same range (atlas_build 2.73 vs 2.71 ms) |
| phase1-baseline.md | git HEAD at measurement time | recorded hash in metadata | WIRED | ff1059c (full hash) recorded; matches git log |
| 01-VALIDATION.md | per-task automated commands | filled map rows | WIRED | 6 rows with real cargo commands, all green |

**Wiring:** 7/7 connections verified

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| blood_init.rs | Segment bytes | blood.segments.storage_bytes() on freshly constructed Blood | Yes — 7,206,420 printed live, matches baseline | FLOWING |
| cpu_particles.rs | Cells | blood.seeds.clone() length | Yes — 13,345 printed live, matches baseline | FLOWING |
| atlas_build.rs | Peak RSS | /proc/self/status VmHWM parse | Yes — numeric kB printed live | FLOWING |
| phase1-baseline.md | All metric tables | Transcribed from captured stdout (gitignored target/baseline-capture/) | Yes — numbers recomputable (throughput arithmetic independently checked) | FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| fmt gate | cargo fmt --all --check | exit 0 | PASS |
| clippy gate | cargo clippy --locked --workspace --all-targets -- -D warnings | exit 0, zero warnings | PASS |
| test gate | cargo test --locked --workspace | exit 0; 28 passed / 0 failed / 1 ignored | PASS |
| blood_init bench | cargo bench --workspace --locked --bench blood_init -- --sample-size 10 | exit 0; smoke median 6.68 ms; Peak RSS 20,056 kB printed | PASS |
| cpu_particles bench | cargo bench --workspace --locked --bench cpu_particles -- --sample-size 10 | exit 0; Cells: 13345; Peak RSS 25,668 kB printed | PASS |
| atlas_build bench | cargo bench --workspace --locked --bench atlas_build -- --sample-size 10 | exit 0; atlas_build 2.73 ms + mesh_vessels both green | PASS |

All bench runs sequential and isolated (per D-05); no capture tests run (Phase 2 gate).

### Probe Execution

No probe scripts declared or conventional (scripts/*/tests/probe-*.sh absent — Rust project with cargo-native gates). The cargo gate + bench commands above serve as the executable probes; all PASS.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
|-------------|------------|-------------|--------|----------|
| PERF-01 | 01-01, 01-02 | Criterion baseline for simulation + anatomy hot paths with env metadata | SATISFIED | 4 bench functions green; latencies + derived throughput + full D-05 metadata block committed in phase1-baseline.md |
| MEM-02 | 01-01, 01-02 | Peak resident memory measured for benchmark workloads | SATISFIED (measurement portion) | VmHWM peak RSS recorded per workload (19,848 / 24,488 / 74,908 kB) + statm sampler figures. The "reduced where justified" clause is Phase 2 work per ROADMAP (traceability marks MEM-02 Partial by design) |
| VER-01 | 01-01, 01-02 | fmt/clippy/test green | SATISFIED (baseline point-in-time) | Green on ff1059c (recorded) and re-verified green on current HEAD efaf607; ongoing per-change-group duty continues in later phases |

No orphaned requirements: REQUIREMENTS.md maps exactly PERF-01, MEM-02, VER-01 to Phase 1 — all claimed by plans and satisfied.

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| — | — | None | — | grep -rnE for TBD/FIXME/XXX/TODO/HACK/PLACEHOLDER/placeholder/coming soon/not yet implemented over simulation/benches, anatomy/benches, and phase1-baseline.md -> empty. Zero unsafe. No stub patterns in bench code (all closures time real library calls). |

**Anti-patterns:** 0 found (0 blockers, 0 warnings)

### Test Quality Audit

Bench targets are measurement harnesses, not correctness tests — no requirement-linked test files were added or weakened in this phase. The existing test suite (28 tests including physiology model assertions in simulation/tests/model.rs) runs unchanged and green. No disabled tests added, no circular test generation. N/A blockers.

### Human Verification

N/A — Infrastructure/foundation phase (benchmark harness + measurement record) with no user-facing elements. All acceptance criteria verified programmatically (gates, bench runs, committed numeric artifacts). No human items.

### Gaps Summary

**No gaps found.** Phase goal achieved: reproducible measurements exist and are committed. Every ROADMAP success criterion is backed by measured evidence in .planning/baselines/phase1-baseline.md, re-verified empirically on the current HEAD. The only deferred item (STATE.md baseline section) is an explicit orchestrator-ownership constraint already covered by orchestrator commit 0f089d7 — informational, not a gap. Ready to proceed to Phase 2 (Aggressive Safe Optimization), which can compare before/after against this baseline.

**Notes for Phase 2:**
- Baseline binary size (~76 MiB) is dominated by embedded GLB assets — interpret size deltas accordingly.
- Anatomy bench VmHWM (74,908 kB) is a combined peak across atlas_build + mesh_vessels in one process.
- Criterion smoke medians vary run-to-run (e.g. blood_init 6.68 ms smoke vs 5.75 ms full run) — Phase 2 comparisons should use full statistical runs matching the baseline protocol (defaults: 100 samples, 3 s warm-up, 5 s measurement).

## Verification Metadata

**Verification approach:** Goal-backward (ROADMAP success criteria as contract, merged with PLAN frontmatter must_haves)
**Must-haves source:** ROADMAP.md Phase 1 Success Criteria + 01-01-PLAN.md / 01-02-PLAN.md frontmatter
**Automated checks:** 23 passed, 0 failed (static greps, git contract checks, 3 gates, 4 bench smoke runs, arithmetic recomputation)
**Human checks required:** 0 (infrastructure phase)

---
*Verified: 2026-12-15T23:15:50Z*
*Verifier: the agent (gsd-verifier)*
