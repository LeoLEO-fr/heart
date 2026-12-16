# Requirements: Pulse Atlas Optimization & Creative Evolution

**Defined:** 2026-12-16
**Core Value:** Simulation stays physically correct and safe; every optimization is measured.

## v1 Requirements

### Performance

- [x] **PERF-01**: Criterion benchmark baseline recorded for simulation and anatomy hot paths (latency, throughput), with environment metadata (compiler, target, profile, hardware)
- [x] **PERF-02**: Hot-path optimizations land with measured before/after improvement and no test regressions

### Memory

- [x] **MEM-01**: Heap allocation/copy reduction in hot paths, measured (allocation counts/bytes where tooling available)
- [x] **MEM-02**: Peak resident memory measured for benchmark workloads and reduced where justified

### Dependencies & Build

- [x] **DEP-01**: Dependency audit completed; removals/additions justified in writing
- [x] **BUILD-01**: Release profile tuning (LTO, codegen-units) evaluated with binary-size and build-time measurements; only justified settings kept

### Safety & Verification

- [ ] **SAFETY-01**: No unsafe blocks, unsafe fn, FFI, or inline assembly anywhere in changed code
- [ ] **VER-01**: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` all green after each change group

### Runtime Memory (v1.1)

- [ ] **RAM-01**: App runtime RSS baseline measured on the running release binary (startup + steady-state VmHWM/VmRSS sampling of the live process), with a per-stage breakdown identifying the top memory consumers
- [ ] **RAM-02**: Steady-state and peak runtime RSS reduced to <= 400 MB max where measurement justifies; measured before/after per change; honest ceiling documented if the target is unreachable
- [ ] **RAM-03**: Zero new unsafe/FFI/asm; physiology contract (MODEL.md + assertions) byte-identical; fmt/clippy/test green; capture parity preserved (no visual regression)

### Experimentation

- [ ] **EXP-01**: `EXPERIMENTS.md` backlog exists and is updated throughout Phase 2 (Idea/Motivation/Complexity/Status/Result)
- [ ] **EXP-02**: At least two experimental features or prototypes implemented with tests on `experiment/creative-evolution`, none merged to main

## Out of Scope

| Feature | Reason |
|---------|--------|
| Remote pushes / releases | Mission permission boundary |
| unsafe / FFI optimizations | Mission hard rule |
| Physiology formula changes | MODEL.md is a contract; optimizations must preserve asserted outputs |
| Test deletion/weakening | Mission hard rule |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| PERF-01 | Phase 1 | Complete |
| PERF-02 | Phase 2 | Complete |
| MEM-01 | Phase 2 | Complete |
| MEM-02 | Phase 1, 2 | Complete (reduced: blood_init -6,652 kB, cpu_particles -5,640 kB, atlas_build -1,784 kB; asset_decode +35,644 kB honest memoization cost) |
| DEP-01 | Phase 2 | Complete (zero unused deps; rayon rejected in writing) |
| BUILD-01 | Phase 2 | Complete (strip=true kept; LTO/CGU rejected by measurement) |
| SAFETY-01 | all | Partial (Phase 2 clean - whitelist only; Phases 3-4 ongoing) |
| VER-01 | all | Partial (Phase 2 end green: 33 passed/1 ignored; Phases 3-4 ongoing) |
| EXP-01 | Phase 4 | Complete (backlog maintained; statuses updated) |
| RAM-01 | Phase 5 (v1.1) | Complete (baseline re-measured on main, 05-METRICS-runtime-baseline.md) |
| RAM-02 | Phase 5 (v1.1) | Satisfied via honest-ceiling clause (target <=400 MB NOT met; ceiling ~1.2 GB peak documented with measured evidence; D-07) |
| RAM-03 | Phase 5 (v1.1) | Complete (safety whitelist-only, physiology intact, gates green, capture parity preserved) |
| EXP-02 | Phase 4 | Pending |

**Coverage:** v1 requirements: 10 total; mapped: 10; unmapped: 0

---
*Requirements defined: 2026-12-16*