# 05-CONTEXT.md — Phase 5 Runtime Memory Optimization (v1.1) locked decisions

**Milestone:** v1.1 Runtime Memory Optimization · **Phase:** 5 · **Branch:** main (8fc0475-era code) · **Date:** 2026-12-16
**Goal:** runtime peak RSS from ~944 MB steady / ~1.29 GB startup peak toward <= 400 MB max, measured.

## Locked decisions (D-01..D-12) — carried from mission rules + v1.0 precedent

- **D-01 (branch):** v1.1 work happens on `main` ONLY. The experiment branch (experiment/creative-evolution, cb15ce4) is out of scope; E-01/E-04 stay unmerged.
- **D-02 (baseline validity):** the 944 MB / 1.29 GB runtime figures were measured on the EXPERIMENT-BRANCH binary (cb15ce4). They are NOT a valid baseline for main. Phase 5 MUST re-measure the runtime baseline on main before any delta claim. The v1.0 mission never measured app runtime RAM (bench processes only: 13-99 MB).
- **D-03 (measurement method):** launch the release binary under the live compositor (Hyprland present); sample /proc/<pid>/status VmRSS + VmHWM every second; per-stage breakdown (atlas build → WGSL shader compile → GPU buffer upload → asset decode → UI steady) via staged instrumentation. Runs are SEQUENTIAL and ISOLATED (no concurrent heavy work). The resident CUDA inference engine (~18 GB RSS) contaminates windows — record it in every env block.
- **D-04 (safe Rust):** whitelist EXACTLY app/src/ui/mobile.rs:19 + app/src/lib.rs:63 (parallel-session-owned, never touch). Zero new unsafe/FFI/asm. Counting GlobalAlloc remains rejected (needs unsafe impl). RSS via /proc sampling only.
- **D-05 (physiology contract):** MODEL.md byte-identical; 5.04 L/min + 120/80 mmHg assertions intact; tests never weakened. Structural interface tests may be re-derived ONLY per the D-18 pinning pattern (justified optimization changing a pinned representation), as in v1.0 wave 2.
- **D-06 (measured claims):** every number measured or transcribed from a committed metrics doc; before/after per change; env metadata incl. global rustflags (-C target-cpu=native -C code-model=small, recorded NOT altered). No invented baselines.
- **D-07 (honest ceiling):** RAM-02 target is <= 400 MB max. If measurement shows the memory floor is higher, DOCUMENT the ceiling with measured evidence — do NOT claim success and do NOT fabricate. The user's target is a goal, not a guarantee.
- **D-08 (visual regression gate):** renderer/geometry changes must pass capture parity: SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored, sequential, parity 0.001, both theme variants (PULSE_THEME=light writes separate PNGs). Capture tests overwrite shared PNGs under target/ — never concurrent with physics edits.
- **D-09 (lockfile):** Cargo.lock committed; --locked + --workspace on every cargo command.
- **D-10 (git):** local commits only; NO remote pushes, no force-push/reset/clean. Main is ~76 ahead of origin — expected, do not sync.
- **D-11 (commit discipline):** atomic commits per task (gsd-sdk query commit); each plan writes a SUMMARY.md; STATE.md/ROADMAP.md are orchestrator-owned (subagents never write them).
- **D-12 (leads, not conclusions):** the known memory leads (exterior.rs OnceLock cache ~+35,644 kB; mesh capacity/GPU buffers per mode; startup transient; egui/eframe; shader compile) are LEADS. The per-stage breakdown (RAM-01) decides what to target — measure first, optimize second.

## Known leads (from v1.0, to be verified by breakdown)

- app/src/exterior.rs: OnceLock GLB parse/decode/maps + JPEG pixels memoization — CPU-side decoded cache +35,644 kB (wave 3 honest cost); GPU texture upload per load(). Binary ~76 MiB include_bytes! GLB/JPEG dominated.
- Vessel meshes: vertex capacity ~0.59M verts (wave 1, -457,320); GPU buffers per mode (Anatomy / Heart section / Microscopy).
- Particles: 13,345 cells (tiny); GPU compute tracer by default.
- Startup spike (1.29 GB at t=2s on the experiment binary): atlas build + shader compile + GPU buffer upload + asset decode.
- Steady 944 MB: retained meshes/textures/UI (egui atlas, fonts) + wgpu internals.

## Out of scope

- Experiment-branch features (E-01 pool, E-04 leads) — v1.0 shipped, not v1.1 targets.
- Physiology formula changes (MODEL.md contract).
- Remote sync / pushes / destructive git.
- Weakening any test.