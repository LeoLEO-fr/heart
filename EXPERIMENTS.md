# EXPERIMENTS.md — Creative Evolution Backlog (EXP-01)

Backlog maintained throughout Phase 2 per EXP-01; implemented on `experiment/creative-evolution` in Phase 4 (never merged to main).
Ideas surfaced during Phase 2 execution are recorded here as candidates, with their measured outcomes.

| ID | Idea | Motivation | Complexity | Status | Result |
|---|---|---|---|---|---|
| E-01 | Persistent thread pool for CPU-fallback advance (amortized spawns) | Wave 4 measured per-frame scoped-thread spawning: parallel 154.07 ms vs single-thread 92.747 ms (-66%) — sync overhead dominated. A pool that spawns threads ONCE and reuses them across the 600 frames could flip the sign of the measurement. | Medium | Backlog (Phase 4 candidate) | Not yet measured — D-12 rule applies: adopt only on measured improvement (CI non-overlap AND >= 5%) |
| E-02 | Memoization eviction / cache cap | Wave 3 OnceLock cache costs +35,644 kB RSS (63,660 -> 99,304 kB) to buy -88.6% decode time. An LRU or size-capped cache could trade some decode speed for resident memory. | Medium | Backlog (Phase 4 candidate) | Trade-off unmeasured; would need a memory-vs-latency Pareto sweep |
| E-03 | Geometry delta-encoding inside the run table | Wave 2 run table cut route storage -91.7% (3,030,740 -> 251,032 B). Segments within a run are sequential vessels — delta-encoding consecutive start points could shrink geometry further (~4.4 MB total storage today). | Medium | Backlog (Phase 4 candidate) | Unmeasured; must preserve exact positions (parity 0.001 gate) |
| E-04 | ECG lead selector UI | Creative feature: let the user switch ECG leads (II / V1 / etc.) in the UI; simulation already computes ECG samples. | Low-Medium | Backlog (Phase 4 candidate) | — |
| E-05 | Interactive flow-parameter sliders | Creative feature: live sliders for heart rate / stroke-volume variants within MODEL.md's declared parameter limits, re-deriving pressure/flow on the fly. | Medium | Backlog (Phase 4 candidate) | Must stay inside MODEL.md parameter limits; physiology assertions untouched |
| E-06 | Particle trail rendering | Creative feature: render short motion trails behind CPU/GPU particles to visualize circulation direction and valve gating. | Medium | Backlog (Phase 4 candidate) | Renderer/shader change; capture parity gate applies |
| E-07 | Vessel label overlay | Creative feature: toggleable 3D labels for major vessels (aorta, pulmonary artery...) using the anatomy graph names. | Low-Medium | Backlog (Phase 4 candidate) | — |

## Notes

- E-01..E-03 are optimization-derived candidates (measured Phase 2 side-results worth revisiting).
- E-04..E-07 are creative/educational feature candidates for the experiment branch.
- Phase 4 requires at least TWO implemented experiments with tests (EXP-02); selection happens at branch time.
- Safe-Rust rule applies to all experiments: zero new unsafe/FFI/asm.