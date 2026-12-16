# 02-05-SUMMARY.md — Dependency audit + release-profile levers + phase-gate record (Wave 5, final)

**Plan:** 02-05 (Phase 02-aggressive-safe-optimization) · **Wave:** 5 of 5 · **Date:** 2026-12-16
**Tasks:** 3/3 · **Status:** COMPLETE — DEP-01, BUILD-01, SAFETY-01, VER-01 all satisfied; all gates green

## Deviation (documented)

The dispatched gsd-executor stalled twice on wave 3; the orchestrator took over wave 4 AND wave 5 execution
manually, following 02-05-PLAN.md discipline exactly (Rule-1 process deviation, executor unavailable).

## Tasks & commits

| Task | Commit | What landed |
|---|---|---|
| 1 — dependency audit | 0070ae2 | 02-DEP-AUDIT.md: per-dep use-site evidence table re-verified at execution HEAD; zero-unused finding; rayon non-adoption justified (D-15, wave-4 negative measurement); unsafe whitelist documented (D-16) |
| 2 — release-profile levers | ed422e2 | Cargo.toml [profile.release] strip=true ONLY; 02-METRICS-release.md: per-lever measured table (stock 73.21 s / 79,892,936 B; strip 67.74 s / 74,670,456 B; thin LTO 85.32 s / 74,866,048 B; fat LTO 140.58 s / 73,280,104 B; CGU=1 57.80 s / 73,114,264 B); dual-reported sizes; GLB caveat; rustflags recorded |
| 3 — phase-gate suite | 5c8babb + 6b441a7 | safety-grep comment reword (5c8babb); 02-METRICS-phase-gate.md: gates at HEAD (fmt/clippy/test exit 0, 33 passed / 1 ignored), physiology contract check, safety grep verbatim, six-target measured bench table with recomputed throughput + Peak RSS, env metadata |

## Lever verdicts (BUILD-01, D-07 measure-per-lever)

- strip = true: KEEP (D-14) — the one clear win: −5,222,480 B (−6.5%), no build-time concern.
- lto thin: reject — NO size benefit vs strip-only (actually slightly larger, within noise) + 26% build time.
- lto fat: reject — build time +107% (140.58 s, confirms RESEARCH prediction) for marginal −1.9% size.
- codegen-units = 1: reject — marginal −2.1% size against GLB-dominated binary; single noisy build-time reading.
- Final [profile.release] = strip = true only. This is the honest outcome the plan anticipates.

## Phase-gate outcomes (VER-01, D-02, D-03/D-18)

- Gates at final HEAD: fmt 0, clippy -D warnings --all-targets 0, test 0 (33 passed / 1 ignored; baseline 28).
- MODEL.md byte-identical since ff1059c (empty diff). model.rs diff = exactly the two D-18-named structural
  tests re-derived in wave 2 (pinning, not weakening) — documented deviation from the plan's literal
  'empty diff' wording, which predates D-18 (locked at the wave-2 checkpoint, in 02-CONTEXT.md).
- Safety grep: literally only mobile.rs:19 + lib.rs:63 (whitelist). Zero new unsafe in waves 1-5.
- Six bench targets measured (full Criterion defaults, sequential/isolated, stdout captured under gitignored
  target/phase2-capture/): blood_init 2.9995 ms (−47.8% vs baseline), cpu_particles 91.926 ms (−1.8%),
  atlas_build 2.3642 ms (−12.7%), mesh_vessels 27.237 ms (−2.3%), asset_decode 2.0195 ms (−88.7% vs
  wave-3 before), parallel_advance single 92.054 ms (parallel 172.23 ms — rejected instrument).
- Throughput recomputed arithmetically: cpu_particles ≈87.1M cell-advances/s (+1.8%); blood_init ≈1.48 GB/s
  of segment bytes constructed (input constant changed by design: storage −38.6% from the run table).
- Peak RSS: blood_init −6,652 kB, cpu_particles −5,640 kB, atlas_build −1,784 kB vs baseline; asset_decode
  +35,644 kB honest memoization cost (wave 3). Allocations class carries the MEM-01 limitation note
  (exact counts un-toolable safely; storage_bytes/RSS/vertex-capacity proxies used).

## Cargo.lock state

Committed; --locked green everywhere. Only Phase-2 change: +1 line (app-side criterion dev-dep reference,
wave 3; no new packages). Profile edits do not touch the lock.

## Constraints honored

- D-05 atomic commits; D-07 per-lever measurement; D-14 dual reporting; D-15 no unjustified deps; D-16
  whitelist; D-17 rustflags recorded not altered. LOCAL COMMITS ONLY. STATE/ROADMAP untouched by this plan.

## Phase 2 complete

All five waves (02-01..02-05) done. Ready for: STATE/ROADMAP/REQUIREMENTS update (orchestrator) →
gsd-verifier goal-backward verification → Phase 3 report → Phase 4 experiment branch.