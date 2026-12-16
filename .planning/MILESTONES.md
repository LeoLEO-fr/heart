# Milestones: Pulse Atlas

## v1.0 — Optimization & Creative Evolution (COMPLETE, 2026-12-16)

Shipped on main (frozen at 8fc0475) + experiment branch experiment/creative-evolution (cb15ce4, never merged):
- Phase 1 measurement baseline (ff1059c) · Phase 2 aggressive safe optimization (VERIFIED passed, 9073048) · Phase 3 final verification/report (3126244) · Phase 4 creative experiments (E-01 pool +35.9%, E-04 ECG lead selector).
- Measured: blood_init -47.8%, atlas_build -12.7%, asset_decode -88.7%, cpu_particles -1.8%, mesh_vessels -2.3%; route storage -91.7%; segment storage -38.6%; strip=true binary -6.5%.
- App runtime RAM first measured on the EXPERIMENT-branch binary (~944 MB steady, ~1.29 GB peak) — these figures were SUPERSEDED by v1.1's main-head measurements (see below).

## v1.1 — Runtime Memory Optimization (COMPLETE, 2026-12-16)

Goal was to reduce the app's runtime peak RSS to <= 400 MB max. Outcome: the <= 400 MB peak is measured-UNREACHABLE on current main (1.24 GB measured); the honest ceiling is documented (D-07) and Phase 5 VERIFIED passed via the roadmap's explicit ceiling clause. No fabricated success.
- Phase 5 (05-runtime-memory-optimization-v1-1): 4 waves, VERIFIED passed (05-VERIFICATION.md, 40e9887), 5/5 success criteria.
- RAM-01 DELIVERED: baseline re-measured on main (startup VmHWM 1.24 GB; steady 871-933 MiB High / 369 MiB Low / 387 MiB Medium); per-stage breakdown; six §6 measurements; consumer attribution — arena/baseline retention #1 (~240-650 MiB gap), pixel caches #2 (192 MiB/variant), wgpu/eframe floor #3 (~240-310 MiB). GPU side = device-local VRAM (0 RSS).
- RAM-02 satisfied via honest-ceiling clause: reduction target <= 400 MB NOT met (peak 1.24 GB). All three optimization waves produced measured negative/no-change results: T1 pixel eviction REJECTED+REVERTED (RSS ~0%, ±195 MiB host volatility swamps the 192 MiB signal), T2 mesh KEEP-AS-IS (<5% of RSS), T3 startup ordering already optimal. Dominant consumer = allocator arena/baseline retention, beyond cache eviction's reach.
- RAM-03 DELIVERED: safety whitelist-only (mobile.rs:19 + lib.rs:63 untouched), MODEL.md byte-identical, physiology assertions intact (5.04 L/min + 120/80 mmHg), 35 tests green, capture parity preserved (PNG sha256 identical), Cargo.lock unchanged.
- Known gaps at close: RAM-02 reduction target unmet (ceiling documented, not claimed). Remaining measured options NOT adopted: arena-discipline experiments (MALLOC_ARENA_MAX), KTX2/f16 as D-15-gated last resorts.
- All commits LOCAL (main ~102 ahead / 0 behind origin); no pushes, no destructive git; experiment branch untouched at cb15ce4.
