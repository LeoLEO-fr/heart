# Requirements: Pulse Atlas Optimization & Creative Evolution

**Defined:** 2026-12-16
**Core Value:** Simulation stays physically correct and safe; every optimization is measured.

## v1 Requirements

### Performance

- [x] **PERF-01**: Criterion benchmark baseline recorded for simulation and anatomy hot paths (latency, throughput), with environment metadata (compiler, target, profile, hardware)
- [ ] **PERF-02**: Hot-path optimizations land with measured before/after improvement and no test regressions

### Memory

- [ ] **MEM-01**: Heap allocation/copy reduction in hot paths, measured (allocation counts/bytes where tooling available)
- [ ] **MEM-02**: Peak resident memory measured for benchmark workloads and reduced where justified

### Dependencies & Build

- [ ] **DEP-01**: Dependency audit completed; removals/additions justified in writing
- [ ] **BUILD-01**: Release profile tuning (LTO, codegen-units) evaluated with binary-size and build-time measurements; only justified settings kept

### Safety & Verification

- [ ] **SAFETY-01**: No unsafe blocks, unsafe fn, FFI, or inline assembly anywhere in changed code
- [ ] **VER-01**: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` all green after each change group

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
| PERF-02 | Phase 2 | Pending |
| MEM-01 | Phase 2 | Pending |
| MEM-02 | Phase 1, 2 | Partial (measured at baseline; reduction pending Phase 2) |
| DEP-01 | Phase 2 | Pending |
| BUILD-01 | Phase 2 | Pending |
| SAFETY-01 | all | Pending |
| VER-01 | all | Partial (baseline green recorded; ongoing per change group) |
| EXP-01 | Phase 4 | Pending |
| EXP-02 | Phase 4 | Pending |

**Coverage:** v1 requirements: 10 total; mapped: 10; unmapped: 0

---
*Requirements defined: 2026-12-16*