# Roadmap: Pulse Atlas Optimization & Creative Evolution

## Overview

Establish a measured baseline, aggressively optimize the stable project on main under safe-Rust rules, verify everything against the physiology contract, then branch off to creative experimentation with a tracked idea backlog.

**Phase Numbering:** integer phases are planned milestone work.

- [x] **Phase 1: Measurement Baseline** - Criterion harness + recorded baseline metrics before any optimization
- [x] **Phase 2: Aggressive Safe Optimization** - memory, hot paths, dependencies, release profile on main (VERIFIED passed, 9073048)
- [x] **Phase 3: Final Verification & Report** - full gates, benchmark comparison, VERIFICATION.md (passed, 3126244)
- [ ] **Phase 4: Creative Experimentation** - experiment/creative-evolution branch, EXPERIMENTS.md backlog, prototypes
- [x] **Phase 5: Runtime Memory Optimization (v1.1)** - VERIFIED passed (40e9887): baseline re-measured on main (peak 1.24 GB / steady 871-933 MiB); RAM-02 honest ceiling documented (<=400 MB peak unreachable; T1 rejected, T2/T3 no-change); RAM-01/03 delivered; 5/5 criteria

## Phase Details

### Phase 1: Measurement Baseline
**Goal**: Reproducible measurements exist so later optimization claims are verifiable, not invented.
**Depends on**: Nothing (first phase)
**Requirements**: PERF-01, MEM-02, VER-01
**Success Criteria** (what must be TRUE):
  1. Criterion benchmarks cover simulation integration and anatomy graph/mesh hot paths and run green
  2. Baseline numbers recorded: benchmark latency, binary size, build time, peak RSS of benchmark run
  3. Environment metadata recorded (rustc version, target, profile, hardware)
  4. fmt/clippy/test gates green on the synchronized HEAD before any optimization commits
**Plans**: 2 plans

Plans:
- [x] 01-01-PLAN.md — Criterion dev-dep + three bench targets (blood_init, cpu_particles, atlas_build/mesh_vessels) with safe VmHWM/statm memory helpers
- [x] 01-02-PLAN.md — Gate re-run on HEAD, measurement runs (bench latency, clean build time, binary size, peak RSS), committed baseline artifact with environment metadata

### Phase 2: Aggressive Safe Optimization
**Goal**: Measurable performance/memory improvements land on main with technical justification per change.
**Depends on**: Phase 1
**Requirements**: PERF-02, MEM-01, MEM-02, DEP-01, BUILD-01, SAFETY-01, VER-01
**Success Criteria** (what must be TRUE):
  1. Each optimization group committed with a written justification and measured before/after numbers
  2. No unsafe code introduced anywhere
  3. Model tests (5.04 L/min, 120/80 mmHg) still pass unchanged
  4. Capture tests (GPU vs CPU) pass where run
  5. fmt/clippy/test gates green at phase end
**Plans**: 5 plans

Plans:
- [x] 02-01-PLAN.md — Reserve-driven allocation reduction in blood_init/atlas_build/mesh_vessels paths + CPU/GPU constant-sync & Cell::advance edge-case tests + phase validation map
- [x] 02-02-PLAN.md — Routes→route-table restructuring (3,030,740 B → ~10 KB), atomic CPU/GPU contract edit, gated by capture parity + model tests, revert on failure (D-11)
- [x] 02-03-PLAN.md — Memoized GLB parse/mesh decode/texture decode (OnceLock, D-13) + app asset_decode bench before/after
- [x] 02-04-PLAN.md — std::thread parallel CPU-fallback advance, measure-first (D-12): adopt only on measured improvement, else documented negative result
- [x] 02-05-PLAN.md — Dependency audit doc (DEP-01) + release-profile lever evaluation with strip=true dual reporting (BUILD-01) + phase-end gate/bench comparison record

### Phase 3: Final Verification & Report
**Goal**: main is stable, verified, and the mission report can be produced from measured data.
**Depends on**: Phase 2
**Requirements**: VER-01, SAFETY-01
**Success Criteria** (what must be TRUE):
  1. Full diff reviewed; every modified file accounted for
  2. Benchmark comparison table filled with only actually measured values
  3. VERIFICATION.md status: passed
  4. Git state recorded: main hash, no remote push
**Plans**: 1 plan

Plans:
- [x] 03-01-PLAN.md — Full diff review (45 files accounted) + measured comparison table + fresh gates at phase-end HEAD + VERIFICATION.md status passed + git-state record

### Phase 4: Creative Experimentation
**Goal**: Original features/prototypes explored and implemented on the experiment branch.
**Depends on**: Phase 3
**Requirements**: EXP-01, EXP-02, SAFETY-01, VER-01
**Success Criteria** (what must be TRUE):
  1. Branch `experiment/creative-evolution` created from optimized main; main untouched afterwards
  2. EXPERIMENTS.md backlog maintained with status updates
  3. At least two experiments implemented with tests; prototypes documented
  4. No merge of experiment branch into main
**Plans**: TBD (ideas generated during execution)

### Phase 5: Runtime Memory Optimization (v1.1)
**Goal**: The running release binary's runtime peak RSS is measured stage-by-stage on main and reduced toward <= 400 MB max, with measured before/after per change and an honest ceiling documented if the target is unreachable.
**Depends on**: Phase 3/4 (completed v1.0 history — Phase 1 measurement methodology and Phase 3 verification gates carry over). v1.1 work resumes on main (frozen at 8fc0475; work continues from current main HEAD).
**Requirements**: RAM-01, RAM-02, RAM-03
**Success Criteria** (what must be TRUE):
  1. Baseline RE-MEASURED on main (not the experiment-branch cb15ce4 binary): startup VmHWM and steady-state VmRSS of the live release process, with a per-stage breakdown (atlas build → WGSL shader compile → GPU buffer upload → asset decode → UI steady-state) identifying the top memory consumers, recorded in `.planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-runtime-baseline.md` with environment metadata (rustc, hardware, global rustflags `-C target-cpu=native -C code-model=small`) and measurement isolation (no concurrent heavy work; the resident CUDA inference engine ~18 GB contaminates windows — noted in the record)
  2. Each optimization wave targets the measured top consumers (leads, NOT conclusions: exterior.rs OnceLock decoded cache ~+35,644 kB honest cost, mesh capacity/GPU buffers per mode, startup transient — atlas build + shader compile + buffer upload + asset decode), and every wave records measured before/after RSS on the running binary; capture parity gate (`SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored`, sequential, parity 0.001, both `PULSE_THEME=light` and dark variants) preserved for renderer/geometry-touching changes
  3. Peak RSS (VmHWM) <= 400 MB max — OR, if measurement shows the floor is higher, the achievable ceiling is documented with measured evidence rather than claimed as success (honest-ceiling clause of RAM-02)
  4. Safety invariant holds: zero new unsafe/FFI/asm beyond the exact whitelist (app/src/ui/mobile.rs:19 + app/src/lib.rs:63, parallel-session-owned, never touch)
  5. Physiology contract intact and gates green at phase end: MODEL.md byte-identical, 5.04 L/min + 120/80 mmHg assertions unchanged, `cargo fmt --all --check` / `cargo clippy --locked --workspace --all-targets -- -D warnings` / `cargo test --locked --workspace` all pass, phase-gate record + VERIFICATION.md with RAM-01/02/03 verdicts; Cargo.lock committed, `--locked --workspace` everywhere; local commits only, no remote pushes
**Plans**: TBD (planned at plan-phase time)

**Notes (mission hard constraints for v1.1):**
- SAFE RUST ONLY; whitelist exactly app/src/ui/mobile.rs:19 + app/src/lib.rs:63 — never touch.
- Git: local commits only; no remote pushes, no force-push/reset/clean. Main-only scope; the experiment/creative-evolution branch (cb15ce4, E-01 pool / E-04 leads) is NOT v1.1 scope.
- Physiology contract: MODEL.md byte-identical; tests never weakened (structural re-derivation allowed only per the D-18 pinning pattern).
- No invented baselines: every number measured or transcribed from a committed metrics doc. The prior ~944 MB steady / ~1.29 GB startup peak was measured on the experiment-branch binary — Phase 5 must re-measure on main before claiming any delta.
- Capture tests (#[ignore], Vulkan RTX 3060) are the visual-regression gate; run sequentially, never concurrent with physics edits.

## Coverage

| Requirement | Phases |
|-------------|--------|
| PERF-01 | 1 |
| PERF-02 | 2 |
| MEM-01 | 2 |
| MEM-02 | 1, 2 |
| DEP-01 | 2 |
| BUILD-01 | 2 |
| SAFETY-01 | 2, 3, 4 |
| VER-01 | 1, 2, 3, 4 |
| EXP-01 | 4 |
| EXP-02 | 4 |
| RAM-01 | 5 |
| RAM-02 | 5 |
| RAM-03 | 5 |

All v1 requirements mapped. v1.1 runtime-memory requirements (RAM-01/02/03) mapped to Phase 5. No gaps.