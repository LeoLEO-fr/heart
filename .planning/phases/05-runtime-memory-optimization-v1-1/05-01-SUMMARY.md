---
phase: 05-runtime-memory-optimization-v1-1
plan: 01
subsystem: runtime-memory-instrumentation
tags: [measurement, ram-01, ram-03, instrumentation, baseline]
requires: []
provides: [per-stage RSS instrumentation, PULSE_MEM_BENCH sampler, retained_bytes() cache introspection, 05-METRICS-runtime-baseline.md measurement authority]
affects: [waves 2-3 targeting decisions (D-12), RAM-02 floor assessment]
tech-stack:
  added: []
  patterns: [env-gated /proc RSS sampler, tracing stage markers, deterministic retained-bytes introspection]
key-files:
  created: [.planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-runtime-baseline.md]
  modified: [app/src/main.rs, app/src/ui/mod.rs, app/src/renderer.rs, app/src/exterior.rs]
decisions:
  - Baseline re-measured on main HEAD 9fdd792 (D-02): startup VmHWM ~1.24 GB, steady VmRSS ~871-933 MiB — NOT the experiment-branch 944 MB/1.29 GB.
  - Variant coexistence ANSWERED: both High pixel sets coexist in variant-visiting sessions (456.3 MiB worst-case retained); T1 worth -384 MiB (visiting) / -192 MiB (single-variant).
  - Dominant steady consumer is startup-transient ARENA retention + baseline floor (~250-600 MiB), NOT the pixel caches — measurement re-ranks research §2.3 (D-12).
  - ≤400 MB PEAK unreachable on current main (measured 1.24 GB); honest ceiling documented (D-07). Research ~280-390 MiB floor estimate is optimistic vs measured.
metrics:
  duration_minutes: ~35
  completed: 2026-12-16T06:15:51Z
  tasks_completed: 2
  tasks_total: 2
  commits: 4
---

# Phase 5 Plan 01: Runtime Memory Instrumentation + Baseline Re-Measurement — Summary

**One-liner:** Env-gated per-stage RSS instrumentation (tracing stage markers + /proc VmRSS/VmHWM sampler + deterministic retained_bytes() cache introspection) landed on main, and the runtime baseline was RE-MEASURED on main HEAD per D-02 — startup VmHWM ~1.24 GB, steady VmRSS ~871-933 MiB — with all six §6 mandatory measurements, the variant-coexistence verdict, and a measured top-consumer attribution table recorded in 05-METRICS-runtime-baseline.md.

Wave 1 is MEASUREMENT ONLY (D-12): no optimization code lands. This plan produces the measurement authority for waves 2-3.

## Tasks Completed

| Task | Name | Commit | Files |
|---|---|---|---|
| 1 (RED) | Failing instrumentation tests (RSS parser, bench gate, retained-bytes) | 60f56e8 | app/src/main.rs, app/src/exterior.rs |
| 1 (GREEN) | Stage markers + PULSE_MEM_BENCH RSS sampler + retained_bytes() | 9fdd792 | app/src/main.rs, app/src/ui/mod.rs, app/src/renderer.rs, app/src/exterior.rs |
| 1 (ext) | Measure cutaway slot retention (coexistence evidence) | 030b7d4 | app/src/exterior.rs |
| 2 | Baseline RE-MEASUREMENT → 05-METRICS-runtime-baseline.md | 1d96543 | .planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-runtime-baseline.md |

TDD gate sequence honored: test(60f56e8) RED → feat(9fdd792) GREEN. The 030b7d4 test commit strengthens coexistence evidence (deviation D-1 below).

## The Six §6 Mandatory Measurements (recorded in 05-METRICS-runtime-baseline.md)

1. **Startup VmHWM + steady VmRSS on main (D-02):** startup VmHWM 1,242,944–1,245,536 kB (1.186–1.188 GiB); steady VmRSS 892,204–955,148 kB (871–933 MiB) across 4 sequential High-heart release runs. NOT the experiment-branch 944 MB / 1.29 GB.
2. **Per-stage breakdown:** process start 6 MiB → wgpu adapter 60 MiB → atlas build +296.8 MiB → Gpu::new +307.3 MiB → exterior decode/upload peak VmHWM 1,213.8 MiB → post-model drop → UI steady 871 MiB (rock-stable).
3. **Variant coexistence — ANSWERED:** both High pixel sets coexist in variant-visiting sessions. High-heart retained 238,154,752 B (192 MiB pixels + 35.1 MiB mesh); cutaway slots measured 38,982,196 + 201,326,592 B; worst-case 478,463,540 B = 456.3 MiB. T1 worth −384 MiB (visiting) / −192 MiB (single-variant). F4 gate naming satisfied (which session/measurement proves coexistence stated explicitly).
4. **First-High-load transient:** transient above steady = 342.5 MiB; rises then partially frees (post-model drop ~282 MB). Per-upload staging isolation NOT resolvable at 250 ms (honest limit; no wgpu-pooling assumption locked).
5. **CPU-vs-GPU split CONFIRMED:** GPU-side textures/buffers do NOT appear in RSS (Medium−Low ≈ 18.9 MB ≈ CPU retained; High−Low ≈ 514.6 MB ≈ CPU retained + rodata + transient arena). Device-local VRAM not in RSS (A1 corroborated). Ranking unchanged.
6. **Allocator headroom:** steady 871–933 MiB vs known consumers ~282–392 MiB → gap ~480–650 MiB. Decisive: even the LOW session (zero exterior assets) sits at 369 MiB → ~240–310 MiB baseline floor in every session. Cache eviction alone does NOT reach ≤400 MB.

Plus: top-consumer attribution table (measured, re-ranks research §2.3), D-07 floor sanity-check (research floor optimistic; honest ceiling: ≤400 MB steady reachable only for Low/Medium-like or High-with-pixels-eliminated; ≤400 MB peak unreachable — 1.24 GB measured), env metadata block (rustc/cargo/GPU/rustflags recorded NOT altered), CUDA-engine (~18.4 GB) contamination note in every env block.

## Deviations from Plan

**D-1. [Rule 2 - measurement completeness] Cutaway slot measured via inline test, not a live section session.**
- **Found during:** Task 2 §6 item 3.
- **Issue:** The live release binary cannot switch to Heart section (mode 1) without a UI click, and the window is native-Wayland (winit bound wl_output globals) — xdotool (XWayland) and hyprctl (no input-injection subcommand) cannot drive it with tools available this session. A live cutaway session was therefore impossible.
- **Fix:** Extended the inline retained_bytes test (commit 030b7d4) to deterministically measure the CUTAWAY_FULL mesh slot (38,982,196 B) and HIGH_CUTAWAY_PIXELS slot (201,326,592 B = 3×4096²×4, asserted). Same arithmetic the live marker uses; coexistence verdict rests on live heart/medium/low measurements + measured cutaway slots + structural OnceLock non-eviction. Documented honestly in the metrics doc (§3, §9.3).
- **Files modified:** app/src/exterior.rs · **Commit:** 030b7d4

**D-2. [Minor - clippy hygiene] exterior.rs imports only `use tracing::debug;`, not `{debug, info}`.**
- The plan text suggested adding both; `info` would be unused in exterior.rs and trip `-D warnings`. renderer.rs uses both (info! for "gpu resources ready", debug! for model/vessel markers). No behavioral impact.

**D-3. [Minor - test consolidation] The retained_bytes inline test was consolidated into one order-safe test.**
- The plan's behavior ("returns 0 before any cache is populated") is preserved as the test's initial assertion; the cutaway measurement was folded into the SAME test function so two tests never race on the shared OnceLock statics under parallel cargo-test execution.

**D-4. [Design note, not a deviation] "ui steady" marker fires before the lazy model build.**
- The first update() frame precedes Model::new (lazy via prepare), so "ui steady" logs retained_bytes=0. The retained attribution lives on the "anatomy model built" marker; the steady RSS figure comes from the post-drop sampler. This is the correct lazy-build ordering, not a defect.

No optimization code landed (D-12 honored). No auth gates encountered. STATE.md / ROADMAP.md untouched (orchestrator-owned, D-11).
## Verification Gates (at HEAD 1d96543)

- `cargo fmt --all --check` — OK
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — clean
- `cargo test --locked --workspace` — 11 test binaries ok, 0 FAILED; exterior asset tests (full_detail_asset 800,000×3 indices, cutaway_assets) + simulation 5.04 L/min / 120/80 mmHg assertions intact (D-05)
- Safety grep: unsafe/FFI/asm ONLY at whitelist app/src/ui/mobile.rs:19 + app/src/lib.rs:63 (0 occurrences elsewhere; whitelist untouched, D-04)
- `git diff HEAD -- MODEL.md simulation/tests/model.rs Cargo.lock` — empty (MODEL.md byte-identical, Cargo.lock unchanged, zero new deps, D-05/D-09)
- PULSE_MEM_BENCH off-by-default PROVEN: default run logs 0 `mem sampler` lines, 2 info markers intact
- Sampler parses VmRSS for per-stage (VmHWM monotonic, peak-only) per Pitfall 2; never touches Gpu/wgpu (Pitfall 3)
- All cargo commands carried `--locked --workspace` (D-09); local commits only, no push/reset/clean (D-10)

## Self-Check: PASSED

- Files FOUND: app/src/main.rs, app/src/ui/mod.rs, app/src/renderer.rs, app/src/exterior.rs, .planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-runtime-baseline.md
- Commits FOUND: 60f56e8 (test RED), 9fdd792 (feat GREEN), 030b7d4 (test ext), 1d96543 (docs metrics)
- `pub fn retained_bytes` present in exterior.rs; `PULSE_MEM_BENCH` present in main.rs; `VmHWM` present in metrics doc (8 occurrences)
- Every metrics number transcribed from actual sampler/marker output (D-06), not invented

## Known Stubs

None. The instrumentation is fully wired (sampler thread live, stage markers at all §5 construction points, retained_bytes() returning deterministic sizes). No placeholder/TODO/mock data flows to any UI. The measurement doc is complete with all six §6 items + attribution table + env metadata.

## Threat Flags

None new. The sampler reads only /proc/self/status (own-process memory stats, T-05-01 accept); no new network endpoints, auth paths, file-access patterns, or schema changes at trust boundaries. Measurement docs are transcribed from committed sampler output (T-05-02 mitigate honored via D-06); env metadata + sequential isolated runs satisfy T-05-03 (repudiation). No package installs proposed (T-05-SC: Cargo.lock unchanged, zero new deps).

## Orchestrator Follow-ups (not actioned here — orchestrator-owned files)

1. Fix ROADMAP criterion-1 path wording: `05-runtime-memory-optimization` → `05-runtime-memory-optimization-v1-1` (F1).
2. Waves 2-3 must NOT transcribe the research ~280-390 MiB floor as a measured ceiling — measurement supersedes it (arena/baseline retention adds ~240-650 MiB). T1/T2 before/after must measure ACTUAL RSS delta.
3. STATE.md / ROADMAP.md remain orchestrator-owned; this subagent wrote neither.
