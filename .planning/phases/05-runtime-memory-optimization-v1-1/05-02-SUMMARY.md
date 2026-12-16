---
phase: 05-runtime-memory-optimization-v1-1
plan: 02
subsystem: infra
tags: [memory, rust, wgpu, tdd, measurement, revert, negative-result]

# Dependency graph
requires:
  - phase: 05-runtime-memory-optimization-v1-1
    provides: 05-01 runtime-memory baseline (instrumentation + measured 871-933 MiB steady / 1.24 GB peak / 456.3 MiB coexistence) that answered the T1 targeting gate
provides:
  - T1 evictable active-variant pixel cache — IMPLEMENTED via TDD then REJECTED at the adoption gate and REVERTED
  - Measured before/after RSS record + PNG byte-identity proof + bench parity (Indices: 2400000)
  - Documented negative result: pixel-cache eviction reduces RETAINED bytes (192 MiB, proven) but does NOT meet the >=5% RSS gate in this environment
  - Method lesson: RSS volatility (+/-195 MiB) swamps a 192 MiB cache signal; use retained_bytes (deterministic) to prove cache reductions
affects: [05-03 mesh-eviction wave, RAM-02/RAM-03 goal re-scoping, future memory-optimization measurement method]

# Tech tracking
tech-stack:
  added: []  # zero new deps; Cargo.lock unchanged
  patterns:
    - "Evictable Option-slot pixel table on Gpu (lock-free, render-thread) — mirrors renderer.rs vessels take() precedent; fired on ANY (Realism, cutaway) change"
    - "Same-window A/B control (rebuild old+new binary back-to-back) to cancel environmental drift — required when RSS volatility >= signal"
    - "re-run fmt+clippy after ANY signature change (cargo test does NOT trigger clippy lints)"

key-files:
  created:
    - .planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-pixel-eviction.md  # before/after record + REJECT verdict
  modified:
    - app/src/exterior.rs      # T1 restructure (RED->GREEN) then REVERTED to pre-change OnceLock state
    - app/src/renderer.rs      # Gpu.pixels + prepare eviction then REVERTED
    - app/src/ui/mod.rs        # retained_bytes(None) call then REVERTED

key-decisions:
  - "T1 ADOPTION GATE REJECTED: measured steady RSS improvement ~0% (single-variant by design; variant-visiting peak unchanged), not >=5% — REVERT per D-12 + Phase 2 wave-1 precedent"
  - "Negative result documented (D-07): cache reduction (192 MiB) is real and proven via retained_bytes, but RSS gate unmet; never claim false success"
  - "Goal re-scope insight: T1 alone cannot reach <=400 MB steady (arena ~250-600 MiB + baseline floor ~240-650 MiB untouched); even perfect eviction (-384 MiB) leaves ~700 MB"

patterns-established:
  - "Deterministic retained_bytes() instrument proves cache reductions when wall-clock RSS is too volatile"
  - "Same-window A/B rebuild control is mandatory for sub-200 MiB memory signals on this host"

requirements-completed: []  # RAM-02/RAM-03 NOT delivered — code reverted; requirements remain open

# Metrics
duration: ~210min
completed: 2026-12-16
---

# Phase 5 Plan 2: T1 Evictable Pixel Cache — Summary

**T1 evictable active-variant pixel cache built via TDD (RED 6d2c552 -> GREEN 3be96d8), measured before/after, then REJECTED at the adoption gate and REVERTED (f5d85bf): the cache reduction is real (192 MiB, proven) but the >=5% RSS gate is unmet because environmental RSS volatility (+/-195 MiB) swamps the signal and the peak is arena-dominated.**

## Performance

- **Duration:** ~210 min (measurement-heavy: baseline captures, same-window A/B controls, variant-visiting sessions)
- **Started:** 2026-12-16T06:30Z (approx, first bench parity run)
- **Completed:** 2026-12-16T10:00Z
- **Tasks:** 3 executed (Task 0 gate MET, Task 1 TDD, Task 2 measure+verdict) — code reverted at the gate
- **Files modified:** 3 source files (reverted) + 2 planning docs

## Accomplishments

- **TDD cycle completed:** RED gate (6d2c552) — failing `pixel_retention_is_active_variant_only` proving the OnceLock 384 MiB coexistence bug; GREEN (3be96d8) — evictable `PixelCache`/`pixel_set`/`variant_assets` on Gpu, active-only retention proven by rewritten test.
- **PNG byte-identity PROVEN:** dark + light capture sha256 IDENTICAL before vs after the restructure (both themes) — the pixel-identical restructure left PNGs unchanged (Pitfall 1 texture check, not just particle parity).
- **Bench parity PROVEN:** `asset_decode` re-run prints `Indices: 2400000` unchanged — decode_path()/heart_full()/HEART_FULL untouched (Pitfall 4).
- **Rigorous same-window A/B control:** rebuilt OLD (aefe4ea) + NEW (3be96d8) binaries back-to-back to cancel environmental drift — decisive for the verdict.
- **Honest negative result documented** (D-07): cache reduction real, RSS gate unmet, never fabricated success.

## Task Commits

Each task committed atomically (local only, D-10/D-11):

1. **Task 0 (gate):** `f624887` (docs) — T1 targeting gate verdict MET, written before any code edit
2. **Task 1 (TDD RED):** `6d2c552` (test) — failing active-only retention test vs OnceLock design
3. **Task 1 (TDD GREEN):** `3be96d8` (feat) — evictable pixel table restructure [REVERTED — carried gate violations]
4. **Task 2 (revert):** `f5d85bf` (revert) — restore pre-change OnceLock state after REJECT verdict
5. **Task 2 (metrics):** `828c298` (docs) — full before/after record + REJECT verdict + negative-result documentation

**Plan metadata:** (this SUMMARY commit)

## Files Created/Modified

- `.planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-pixel-eviction.md` — created: before/after VmRSS/VmHWM, retained-bytes delta, env metadata, PNG sha256, REJECT verdict, lessons
- `app/src/exterior.rs` — modified (T1 restructure) then REVERTED to aefe4ea OnceLock state
- `app/src/renderer.rs` — modified (Gpu.pixels + prepare eviction) then REVERTED
- `app/src/ui/mod.rs` — modified (retained_bytes(None)) then REVERTED

## Decisions Made

- **REJECT T1 at the adoption gate** — measured steady RSS improvement ~0% (not >=5%); variant-visiting peak unchanged; results not consistent (environmental volatility). Reverted per D-12 + Phase 2 wave-1 precedent.
- **Document negative result, not success** (D-07) — the 192 MiB cache reduction is real (proven via retained_bytes + unit test) but the RSS gate is unmet; recorded honestly in 05-METRICS-pixel-eviction.md.
- **Goal re-scope flagged** — T1 alone cannot reach <=400 MB steady; the arena + baseline floor dominate and are untouched by pixel eviction. Future waves must address those or re-scope RAM-02.

## Deviations from Plan

### Auto-fixed / gate-driven issues

**1. [Gate violation - regression] GREEN commit carried fmt + clippy violations**
- **Found during:** Task 2 (post-hoc A/B control + gate re-check)
- **Issue:** 3be96d8 added an 8th argument to `Model::new` (`pixels`) triggering `clippy::too_many_arguments` under `-D warnings`, plus a fmt import-order violation. Committed without re-running clippy/fmt after the signature change (cargo test does NOT trigger clippy lints).
- **Fix:** Resolved by REVERTing the code to the pre-change state (f5d85bf); gates re-verified green (fmt=0, clippy=0, all tests pass).
- **Verification:** `git diff aefe4ea HEAD -- <code files>` empty; fmt/clippy/test green on restored state.
- **Committed in:** f5d85bf (revert)

**2. [Measurement limitation - Rule 3 adjacent] RSS could not resolve the 192 MiB signal**
- **Found during:** Task 2 (before/after measurement)
- **Issue:** Environmental RSS volatility (+/-195 MiB; same binary 914,756 vs 1,114,968 kB at two times) swamps the 192 MiB cache signal; peak dominated by arena transients; freed pages not returned.
- **Fix:** Used the deterministic `retained_bytes` instrument + same-window A/B to prove the cache reduction and cancel drift; documented RSS as corroborating-only.
- **Committed in:** 828c298 (metrics doc)

**3. [Order correction - F2] Baseline PNGs captured BEFORE any eviction code**
- **Found during:** Task 2 start
- **Issue:** Plan checker flag F2 requires baseline capture first.
- **Fix:** Captured dark + light baselines at aefe4ea before any code edit; verified capture determinism (sha256 identical across re-run).
- **Committed in:** 828c298 (recorded in metrics doc)

---

**Total deviations:** 3 (1 gate-violation regression resolved by revert, 1 measurement-limitation handled via deterministic instrument, 1 order correction honored)
**Impact on plan:** The restructure was correct and safe (PNG-identical, tests green, bench parity) but the RSS adoption gate is unmet, so it is reverted. No scope creep; the negative result is fully documented for future waves.

## Issues Encountered

- **Environmental RSS volatility:** the host's RSS swings ~195 MiB for identical code across time, making a 192 MiB cache signal unresolvable by wall-clock RSS. Resolved via same-window A/B + deterministic retained_bytes.
- **Missed clippy/fmt after signature change:** cargo test doesn't run clippy lints; the 8-arg `Model::new` violation was only caught post-hoc. Resolved by revert + gate re-verification. Lesson recorded for future waves.
- **Capture-process RSS sampling:** first sampler missed the test process during the debug-compile window; re-run with a poll-until-exit sampler captured 37-52 points.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- **Pixel/mesh eviction remains an OPEN lever.** The OnceLock coexistence design is retained; T1 was reverted. A future wave (or 05-03 mesh eviction) should either (a) use a measurement method that resolves sub-200 MiB signals (deterministic retained_bytes / allocator introspection), or (b) re-scope RAM-02's <=400 MB goal to the arena + baseline floor (~240-650 MiB), which pixel/mesh cache eviction cannot address.
- **Blocker/concern:** RAM-02's goal (<=400 MB steady) is NOT reachable by cache eviction alone — current steady is ~1.1 GB in both designs. The dominant consumers are the startup arena (~250-600 MiB) and baseline floor, untouched by T1.
- **Method asset:** the same-window A/B rebuild control + deterministic retained_bytes instrument are reusable for any future sub-200 MiB memory measurement on this host.

## Self-Check: PASSED

- Files: 05-02-SUMMARY.md FOUND, 05-METRICS-pixel-eviction.md FOUND
- Commits: f624887, 6d2c552, 3be96d8, f5d85bf, 828c298 all FOUND
- Code revert: `git diff aefe4ea HEAD -- <code files>` empty (fully reverted to pre-change OnceLock state)
- Gates on final HEAD: fmt=0, clippy=0 (green)

---
*Phase: 05-runtime-memory-optimization-v1-1*
*Completed: 2026-12-16*
