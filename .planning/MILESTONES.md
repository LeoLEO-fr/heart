# Milestones: Pulse Atlas

## v1.0 — Optimization & Creative Evolution (COMPLETE, 2026-12-16)

Shipped on main (frozen at 8fc0475) + experiment branch experiment/creative-evolution (cb15ce4, never merged):
- Phase 1 measurement baseline (ff1059c) · Phase 2 aggressive safe optimization (VERIFIED passed, 9073048) · Phase 3 final verification/report (3126244) · Phase 4 creative experiments (E-01 pool +35.9%, E-04 ECG lead selector).
- Measured: blood_init -47.8%, atlas_build -12.7%, asset_decode -88.7%, cpu_particles -1.8%, mesh_vessels -2.3%; route storage -91.7%; segment storage -38.6%; strip=true binary -6.5%.
- App runtime RAM first measured: ~944 MB steady-state, ~1.29 GB startup peak (VmHWM) — the v1.1 target.

## Current: v1.1 — Runtime Memory Optimization (PLANNING)

Goal: reduce the app's runtime peak RSS from ~944 MB steady / ~1.29 GB startup peak to <= 400 MB max, measured, safe-Rust, on main.