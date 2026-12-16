---
phase: 05-runtime-memory-optimization-v1-1
plan: 03
subsystem: infra
tags: [memory, rust, wgpu, measurement, negative-result, conditional-gate, keep-as-is]

# Dependency graph
requires:
  - phase: 05-runtime-memory-optimization-v1-1
    provides: 05-01 runtime-memory baseline (measured 871-933 MiB steady / 1.24 GB peak / +342.5 MiB transient / mesh ~80 MiB retention) that answers the T2/T3 targeting gates; 05-02 T1 pixel-eviction REJECTED+REVERTED (negative result + ±195 MiB volatility lesson + deterministic retained_bytes instrument)
provides:
  - T2/T3 gate verdicts with measured evidence (05-METRICS-mesh-startup.md)
  - Documented negative/marginal-value results: T2 mesh keep-as-is, T3 ordering already optimal — NO code change
  - Current-HEAD corroboration: peak VmHWM 1,241,332 kB / steady 893 MiB / bench Indices 2400000 / capture sha256 + determinism
  - Re-validated honest ceiling: <=400 MB peak unreachable on current main (arena + baseline floor dominate)
affects: [RAM-02/RAM-03 goal re-scoping, future memory waves must target arena/baseline floor or KTX2 (T4), measurement method (retained_bytes over noisy RSS)]

# Tech tracking
tech-stack:
  added: []  # zero new deps; Cargo.lock unchanged
  patterns:
    - "Conditional-gate discipline: literal criterion MET but substantive value below adoption threshold -> document negative result, do not force the change (do-not-force-it)"
    - "Deterministic retained_bytes instrument preferred over wall-clock RSS when the signal (40-80 MiB) is unresolvable under +/-195 MiB host volatility"
    - "VERIFY-ONLY analogs (2a mesh_clone sole transient; 3a sequential decode->upload->drop) confirmed by code reading, no code change"
    - "Re-measure at current HEAD to confirm code-state validity before reusing prior-wave numbers (git diff aefe4ea HEAD empty)"

key-files:
  created:
    - .planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-mesh-startup.md  # T2/T3 gate verdicts + measured negative-result record
  modified: []  # NO source files changed — both conditional gates resolve to documented no-change verdicts

key-decisions:
  - "T2 mesh eviction: KEEP-AS-IS — literal gate (mesh retention >=40 MiB) MET (heart 35.1 + cutaway 37.2 = 72.3 MiB; ~79 MiB all four), but substantive value marginal: pixels (192 MiB/variant) remain dominant after T1 rejection, eviction removes only the INACTIVE variant's mesh (~35-40 MiB) in variant-visiting sessions, ZERO single-variant benefit, <5% of steady RSS, RSS-unresolvable, freed pages not returned (Wave 2 proof). Research 'keep mesh OnceLocks (10x smaller)' validated. No code change."
  - "T3 startup ordering/drop: NO JUSTIFIED CHANGE — gate MET on transient dominance (+340 MiB above steady, peak 1.24 GB), but ordering discipline already optimal (Analog 3a verified: sequential decode->upload->drop, mesh_clone dropped, vessel lazy, overview conditional); per-upload overlap unresolvable at 250 ms; no measured overlap to fix; peak arena-dominated. No code change."
  - "Honest ceiling restated (D-07): <=400 MB peak NOT reachable on current main (measured 1.24 GB); ceiling ~1.2 GB until startup-transient/arena discipline or KTX2 (T4). Mesh/pixel eviction cannot reach it."
  - "RAM-02/RAM-03 remain OPEN — not delivered by cache eviction; arena + baseline floor (~240-650 MiB) dominate."

patterns-established:
  - "Do-not-force-it: when a conditional gate's literal criterion is met but the substantive value is below the adoption threshold, document the negative result rather than implementing a change that cannot meet the gate."
  - "VERIFY-ONLY analogs satisfy the plan's reuse-verify sub-checks without code change."

requirements-completed: []  # RAM-02/RAM-03 NOT delivered — no code change; requirements remain open

# Metrics
duration: ~45min
completed: 2026-12-16
---

# Phase 5 Plan 3: T2 Mesh Eviction + T3 Startup Staging — Summary

**Conditional Wave 3 resolved to TWO documented no-change verdicts: T2 (mesh-cache eviction) KEEP-AS-IS and T3 (startup ordering/drop) already-optimal. Both gates' literal criteria are MET, but the measured substantive value falls below the adoption threshold, so per the do-not-force-it discipline the negative/marginal results are documented with arithmetic — no source code changed, no TDD cycle, no revert needed.**

## Performance

- **Duration:** ~45 min (gate analysis + current-HEAD re-measurement + bench/capture parity)
- **Completed:** 2026-12-16
- **Tasks:** 3 executed (Task 0 gate verdicts, Task 1 T2 verdict, Task 2 T3 verdict) — all resolve to documented no-change outcomes
- **Files modified:** 0 source files (2 planning docs created)

## Accomplishments

- **T2/T3 gate verdicts recorded with measured evidence** (05-METRICS-mesh-startup.md §1) BEFORE any code edit — T2 literal criterion MET (72.3 MiB heart+cutaway mesh retention), T3 MET on transient dominance (+340 MiB above steady, peak 1.24 GB).
- **T2 KEEP-AS-IS verdict (arithmetic, §2):** mesh is Wave-1 attribution rank #4, 5× smaller than the dominant pixel consumer (192 MiB/variant, retained after T1 rejection). Eviction removes only the INACTIVE variant's mesh (~35-40 MiB) in variant-visiting sessions; ZERO single-variant steady benefit (active retained by design — the same structural problem that drove Wave 2's T1 rejection); <5% of steady RSS; unresolvable under ±195 MiB volatility; freed pages not returned. Research's "keep mesh OnceLocks" option validated. **No code change.**
- **T3 NO-JUSTIFIED-CHANGE verdict (§3):** Analog 3a verified — decode→upload→drop is ALREADY sequential; mesh_clone (sole transient) dropped after Geometry::new upload; vessel build lazy + dropped; overview conditional; post-model drop frees ~281 MB. Per-upload overlap unresolvable at 250 ms; no measured overlap to fix; peak arena-dominated. **No code change.**
- **Analog 2a verified (VERIFY-ONLY):** mesh_clone (exterior.rs:103-108) is the SOLE transient duplicate, dropped after Geometry::new (renderer.rs:37-46) upload — no second retained copy. Nothing to add/remove.
- **Current-HEAD corroboration (§4):** code byte-identical to Wave-1 measured state (git diff aefe4ea HEAD empty) → Wave-1 numbers valid; fresh release-binary run confirms peak VmHWM 1,241,332 kB / steady 893 MiB / transient ~340 MiB. Bench parity Indices: 2400000 + peak RSS 104,336 kB. Capture dark+light sha256 recorded + determinism confirmed (no code change → before=after by construction).
- **Honest ceiling restated (D-07):** ≤400 MB peak unreachable on current main; ceiling ~1.2 GB until arena/baseline-floor work or KTX2 (T4).

## Task Commits

Each task committed atomically (local only, D-10/D-11). Since both conditional gates resolve to NO code change, the deliverable is the documented verdict record (no per-task code commits, no revert):

1. **Task 0 + Task 1 + Task 2 (consolidated verdict record):** `b417e41` (docs) — 05-METRICS-mesh-startup.md: T2/T3 gate verdicts + KEEP-AS-IS / no-justified-change analysis + current-HEAD measurements + adoption verdicts. (Tasks 1/2 produce no code, so their verdicts live in this single doc; committed together as the wave's verdict record.)

**Plan metadata:** (this SUMMARY commit)

## Files Created/Modified

- `.planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-mesh-startup.md` — created: T2/T3 gate verdicts, mesh-retention arithmetic, transient anatomy, current-HEAD peak/steady + bench + capture measurements, adoption verdicts, lessons.
- **NO source files modified** — app/src/exterior.rs, app/src/renderer.rs, app/src/ui/mod.rs untouched (git diff vs Wave-1 state empty).

## Decisions Made

- **T2 KEEP-AS-IS (no mesh-eviction code change):** literal gate met but substantive value below the ≥5% adoption threshold on every resolvable metric; zero single-variant benefit; RSS-unresolvable; Wave-2 precedent (freed pages not returned). Documented negative/marginal result, not forced.
- **T3 no justified change (no ordering/drop code change):** ordering discipline already optimal (Analog 3a verified); per-upload overlap unresolvable; peak arena-dominated. Transient anatomy documented.
- **Honest ceiling + goal re-scope (D-07):** ≤400 MB peak unreachable; RAM-02/RAM-03 remain open; future waves must target the arena/baseline floor (~240-650 MiB) or KTX2 (T4), not mesh/pixel cache eviction.

## Deviations from Plan

### Auto-fixed / gate-driven outcomes

**1. [Conditional-gate outcome — no code change] T2 literal gate MET but substantive value below adoption threshold**
- **Found during:** Task 1 (mesh-value evaluation)
- **Issue:** The plan's T2 gate operational criterion (mesh retention ≥ ~40 MiB) is MET, but the measured substantive value (eviction removes only the inactive variant's ~35-40 MiB; pixels 192 MiB/variant remain dominant after T1 rejection; <5% of steady; RSS-unresolvable; zero single-variant benefit) falls below the ≥5% adoption gate. Wave 2 proved the identical pattern (pixel eviction) produces ~0% RSS and freed pages are not returned.
- **Resolution:** Applied the plan's Task 1 escape ("keep mesh OnceLocks if the small-mesh option wins on measurement") + do-not-force-it discipline → documented KEEP-AS-IS verdict with arithmetic; NO code change, NO TDD cycle (eviction tests apply only if implemented).
- **Committed in:** b417e41 (metrics doc §2)

**2. [Conditional-gate outcome — no code change] T3 ordering discipline already optimal**
- **Found during:** Task 2 (transient-anatomy evaluation)
- **Issue:** T3 gate MET on transient dominance, but the code is ALREADY sequential decode→upload→drop with every transient dropped (Analog 3a verified), and per-upload overlap is unresolvable at 250 ms sampling — no measured overlap to fix. The plan's allowed "explicit drop of decoded intermediates between uploads IF measurement shows overlap" does not apply (no fixable overlap; decoded images are the retained pixel cache, out of scope after T1 rejection).
- **Resolution:** Documented NO-JUSTIFIED-CHANGE verdict + transient anatomy; NO code change; no capture-gate trigger (no upload-path change).
- **Committed in:** b417e41 (metrics doc §3)

**3. [Measurement validity — Rule 3 adjacent] Reused Wave-1 numbers after confirming code-state identity**
- **Found during:** Task 0
- **Issue:** Wave-1 baseline numbers were measured at 9fdd792-era code; needed to confirm they remain valid at HEAD 5d361b8.
- **Fix:** Confirmed `git diff aefe4ea HEAD -- exterior.rs renderer.rs ui/mod.rs` EMPTY (Wave 2 reverted to pre-change state) → Wave-1 numbers valid; re-measured peak/steady at current HEAD to corroborate (1,241,332 kB / 893 MiB).
- **Committed in:** b417e41 (metrics doc §0/§4)

---

**Total deviations:** 3 (2 conditional-gate no-change outcomes, 1 measurement-validity confirmation)
**Impact on plan:** Both conditional gates resolved to documented no-change verdicts. No scope creep; no fabricated improvements; negative/marginal results fully documented for future waves. RAM-02/RAM-03 remain open.

## Issues Encountered

- **Marginal-value judgment:** T2's literal gate criterion is met but its actual RSS value is below the adoption threshold. Resolved by applying the plan's keep-as-is escape + do-not-force-it discipline, documented with arithmetic rather than forcing a change that cannot meet the gate.
- **RSS unresolvability:** the 40-80 MiB mesh signal is the same class Wave 2 flagged as unresolvable under ±195 MiB volatility; retained_bytes can prove cache reductions but a ~40 MiB worst-case reduction below the 5% gate does not justify a restructure + re-decode hitch.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- **Mesh/pixel eviction is a CLOSED lever for this milestone.** T1 (pixels) rejected/reverted in Wave 2; T2 (mesh) keep-as-is in Wave 3. Cache eviction cannot reach RAM-02's ≤400 MB goal — the dominant consumers are the startup arena (~250-600 MiB) + baseline floor (~240-310 MiB), untouched by cache eviction.
- **Future ≤400 MB work must target:** (a) startup-transient/allocator-arena discipline, (b) the wgpu/eframe baseline floor, or (c) KTX2 texture compression (T4, dependency-gated — out of scope, zero-new-deps rule).
- **Method asset:** deterministic retained_bytes instrument + same-window A/B + current-HEAD code-state validity check are reusable for any future sub-200 MiB memory measurement on this host.
- **Blocker/concern:** RAM-02's ≤400 MB goal is NOT reachable by any wave-3 lever; orchestrator should re-scope RAM-02 or commit to arena/baseline-floor/KTX2 work in a future phase.

## Self-Check: PASSED

- Files: 05-METRICS-mesh-startup.md FOUND (committed b417e41); 05-03-SUMMARY.md (this commit)
- Commits: b417e41 FOUND
- Code unchanged: `git diff aefe4ea HEAD -- app/src/exterior.rs app/src/renderer.rs app/src/ui/mod.rs` EMPTY (no code change vs Wave-1 measured state)
- Gates on final HEAD: fmt=0, clippy=0, cargo test --locked --workspace green
- Invariants: MODEL.md + simulation/tests/model.rs unchanged; Cargo.lock unchanged; unsafe only at whitelist mobile.rs:19 + lib.rs:63; bench Indices 2400000 unchanged; capture dark+light sha256 recorded + determinism confirmed

---
*Phase: 05-runtime-memory-optimization-v1-1*
*Completed: 2026-12-16*