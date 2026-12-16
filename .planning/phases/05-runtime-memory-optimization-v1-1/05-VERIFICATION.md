---
phase: 05-runtime-memory-optimization-v1-1
verified: 2026-12-16T07:32:33Z
status: passed
score: 5/5 success criteria verified
overrides_applied: 0
re_verification: false
final_status: passed-with-caveats
caveats:
  - "RAM-02 reduction target (<= 400 MB) NOT met — satisfied via the ROADMAP SC3 honest-ceiling OR-clause with measured evidence (D-07). Zero adopted code changes landed; zero RSS reductions claimed."
  - "Raw measurement artifacts (RSS samples, PNG sha256 files) live in /tmp/opencode/ (transient, not committed); the committed metrics docs carry the transcribed figures per D-06. Verifier re-confirmed key figures against the surviving /tmp artifacts."
  - "Wave-4 clippy passed via fingerprint cache (code byte-identical to Wave-3 fresh run). Verifier re-ran clippy at HEAD 6a62b74 — cache hit, clean, valid because source is unchanged."
---

# Phase 5: Runtime Memory Optimization (v1.1) Verification Report

**Phase Goal:** The running release binary's runtime peak RSS is measured stage-by-stage on main and reduced toward <= 400 MB max, with measured before/after per change and an honest ceiling documented if the target is unreachable.
**Verified:** 2026-12-16T07:32:33Z (HEAD 6a62b74)
**Status:** passed (passed-with-caveats)
**Re-verification:** No — initial verification

## Verification Method

Goal-backward, adversarial: SUMMARY claims treated as untrusted; every criterion checked against the codebase, git state, raw measurement artifacts, and fresh gate runs performed by the verifier at HEAD 6a62b74.

## Criterion-by-Criterion Verdicts

### SC1 — Baseline RE-MEASURED on main (not cb15ce4), per-stage breakdown, top consumers, env metadata, isolation — ✓ PASS

| Check | Evidence (verified by verifier) |
|---|---|
| Doc exists with all six §6 measurements | `.planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-runtime-baseline.md` (committed 1d96543): §1 startup/steady, §2 per-stage breakdown, §3 variant coexistence, §4 first-High transient, §5 CPU-vs-GPU split, §6 allocator headroom — all six present |
| D-02 honored (main, NOT cb15ce4) | §1: measured HEAD 9fdd792/030b7d4; startup VmHWM 1,242,944–1,245,536 kB, steady 892,204–955,148 kB; doc states cb15ce4 944 MB/1.29 GB figures appear ONLY as the invalid comparison D-02 forbids |
| Raw-artifact corroboration | Verifier read `/tmp/opencode/mem/run-a1.samples`: last samples show `hwm_kib=1242944 rss_kib=892204` — EXACT match to doc §1. Six run-sample files exist (a1/a2/a3/b-medium/c-low/e-coexist) |
| Per-stage breakdown + attribution table | §2 stage curve (start 6 MiB → wgpu +54 MiB → atlas build +296.8 MiB → Gpu::new +307.3 MiB → decode/upload peak 1,242,944 kB → drop → steady 892,204 kB); §8 ranked attribution (arena #1, pixels #2, baseline floor #3, meshes #4, rodata #5, blood/atlas #6, GPU #7 = 0 RSS) |
| Env metadata + isolation note | §0: rustc/cargo 1.99.1, RTX 3060 / driver 620.85.02 Vulkan, rustflags `-C target-cpu=native -C code-model=small` recorded NOT altered, Hyprland live, CUDA-engine ~18.4 GB contamination noted, sequential/isolated discipline, SIGTERM exit 143 |
| ROADMAP path fix (F1) | ROADMAP criterion 1 now names the real `-v1-1` dir (fixed by orchestrator commit e18917b — verified in ROADMAP.md) |

### SC2 — Waves targeted MEASURED top consumers (leads-not-conclusions), measured before/after, capture parity preserved — ✓ PASS

| Check | Evidence |
|---|---|
| Gate-before-code ordering (D-12) | Git log order: f624887 (T1 gate verdict MET, docs) precedes 6d2c552 (test) / 3be96d8 (feat); pixel-eviction doc §0 states verdict written BEFORE any code edit, citing baseline §3/§8 measured figures — not transcription of research |
| T1 before/after measured | 05-METRICS-pixel-eviction.md §3/§3b/§4: same-window A/B (OLD 1,114,968 vs NEW 1,131,204 kB steady = +1.4% noise; volatility proof 914,756 ↔ 1,114,968 kB = ±195 MiB); variant-visiting peak unchanged; REJECT verdict at adoption gate |
| T2/T3 verdicts trace to measured evidence | 05-METRICS-mesh-startup.md §1/§2/§3: T2 literal gate MET (72.3 MiB heart+cutaway mesh) but KEEP-AS-IS on arithmetic (inactive-variant-only saving 35–40 MiB < 5% gate); T3 gate MET on transient dominance (348,092 kB) but ordering already optimal (Analog 3a code-verified) — both no-change, documented, not fabricated |
| Capture parity preserved (Waves 2–3) | Verifier REPRODUCED the sha256 comparisons from surviving artifacts: dark 11 hashes in `/tmp/opencode/pixel-parity-05-02/after-dark.sha256` byte-identical to `before-dark.sha256` (diff exit 0); light before/after identical (exit 0); dark rerun determinism identical; Wave-3 `pixel-parity-05-03` rerun determinism identical. Bench parity Indices: 2,400,000 recorded in both wave docs |
| Renderer/geometry state at HEAD | `git diff f5d85bf HEAD -- . ':(exclude).planning'` EMPTY (verifier-run) — T1 fully reverted, T2/T3 never landed; net code change vs phase start = Wave-1 instrumentation only (exterior.rs +63, main.rs +69, renderer.rs +18, ui/mod.rs +14) |

### SC3 — Peak <= 400 MB OR documented honest ceiling with measured evidence — ✓ PASS (via honest-ceiling clause)

| Check | Evidence |
|---|---|
| Target status | Measured peak VmHWM 1.24 GB (1,242,944–1,245,536 kB Wave 1; 1,241,332 kB Wave 3 re-measurement) — <= 400 MB peak NOT reachable. RAM-02 verdict: TARGET NOT MET, ceiling documented (gate doc §6) |
| Ceiling documented with MEASURED evidence (D-07) | Baseline §7: steady <= 400 MB reachable only Low (377,608 kB = 369 MiB) / Medium (396,500 kB = 387 MiB) — both measured live sessions; High steady 871–933 MiB; peak ceiling ~1.2 GB; arena/baseline gap ~480–650 MiB measured vs known consumers; research floor ~280–390 MiB explicitly labeled ESTIMATE superseded by measurement |
| No fabricated success | Zero adopted changes: T1 REJECTED/REVERTED (f5d85bf), T2 KEEP-AS-IS, T3 no-justified-change. Gate doc §6: "Zero adopted code changes landed -> zero measured RSS reductions to claim." KTX2/f16 recorded as UNRESOLVED options, NOT adopted; Cargo.lock unchanged (verifier: diff 8fc0475..HEAD = 0 bytes) |
| Clause legitimacy | ROADMAP SC3 is explicitly an OR-clause ("<= 400 MB max — OR ... the achievable ceiling is documented with measured evidence rather than claimed as success"). The phase goal wording itself includes "and an honest ceiling documented if the target is unreachable." The ceiling IS documented with measured figures in three committed metrics docs + gate doc. Criterion satisfied as written |

### SC4 — Zero new unsafe/FFI/asm beyond exact whitelist — ✓ PASS (verifier ran the grep fresh at HEAD)

Verifier-run `grep -rnE 'unsafe|extern "C"|asm!' anatomy/src simulation/src app/src` at HEAD 6a62b74 returned EXACTLY two hits:
- `app/src/ui/mobile.rs:19` — `let view = unsafe { window.ui_view.cast::<objc2_ui_kit::UIView>().as_ref() };` (whitelist, untouched)
- `app/src/lib.rs:63` — `#[unsafe(no_mangle)]` (whitelist, untouched)

Zero new unsafe/FFI/asm anywhere. Counting GlobalAlloc not introduced. Whitelist files never modified by Phase 5 (confirmed via .rs diff scope: only exterior.rs/main.rs/renderer.rs/ui/mod.rs changed, all Wave-1 instrumentation).

### SC5 — Physiology contract intact, gates green, Cargo.lock unchanged, local commits only, phase-gate record — ✓ PASS (verifier ran gates fresh at HEAD)

| Check | Verifier-run evidence at HEAD 6a62b74 |
|---|---|
| MODEL.md byte-identical | `git diff 8fc0475 HEAD -- MODEL.md simulation/tests/model.rs` = 0 bytes |
| Assertions unchanged | simulation/tests/model.rs:6 `assert_eq!(p.output(), 5.04)`; :9 `assert!((s - 120.).abs() < 0.001 && (d - 80.).abs() < 0.001)` — intact, tests green |
| fmt/clippy/test green | Fresh runs: `cargo fmt --all --check` exit 0; `cargo clippy --locked --workspace --all-targets -- -D warnings` clean (cache-valid: code byte-identical to Wave-3 fresh run); `cargo test --locked --workspace` — 11 binaries, 35 passed / 0 failed / 1 ignored (capture test, per AGENTS.md) |
| Cargo.lock | `git diff 8fc0475 HEAD -- Cargo.lock` = 0 bytes; zero new deps |
| Git state | main @ 6a62b74; `git rev-list --left-right --count origin/main...HEAD` = 0 behind / 102 ahead (expected per D-10); reflog shows NO push/reset/force/clean operations (matches were commit messages mentioning cargo clean); working tree clean; experiment/creative-evolution untouched at cb15ce4 |
| Phase-gate record | 05-METRICS-phase-gate.md (committed c7a8f14) with fresh gates at ac94121, safety/physiology/git invariants, consolidated measured before/after table (every cell traceable to committed metrics docs), RAM-01/02/03 verdict evidence |
| VERIFICATION.md with RAM verdicts | This document |
| No test weakening | .rs diff since phase start contains only 3 non-test deletions (Wave-1 instrumentation edits: struct-literal lines + one Geometry::new call rewrite); Wave-1 tests ADDED (retained_bytes + parser/gate tests); Wave-2 experimental tests added then reverted WITH the code (documented negative result — removal of phase-added experiment tests is not weakening of the pre-existing suite) |

## RAM Requirement Verdicts

| Req | Gate-doc verdict | Verifier assessment | Evidence |
|---|---|---|---|
| RAM-01 | DELIVERED | ✓ SATISFIED | Baseline re-measured on main HEAD (not cb15ce4), per-stage breakdown, top-consumer attribution, env metadata, isolation note — 05-METRICS-runtime-baseline.md (1d96543); raw samples corroborate |
| RAM-02 | TARGET NOT MET — honest ceiling documented | ✓ SATISFIED VIA CEILING CLAUSE (reduction target NOT met) | Requirement text includes "honest ceiling documented if the target is unreachable"; ceiling documented with measured figures (peak 1.24 GB; steady <= 400 MB only Low/Medium) in baseline §7, pixel §6, mesh §6, gate §6. Zero adopted changes; zero reductions claimed. NOT a reduction success |
| RAM-03 | DELIVERED | ✓ SATISFIED | Safety whitelist-only (fresh grep), MODEL.md byte-identical, assertions intact, gates green (fresh at HEAD), Cargo.lock unchanged, capture parity preserved (PNG sha256 identical Waves 2–3, verifier-reproduced) |

Consistent with the gate doc throughout. No contradiction found.

## Deviation Adjudication

| Wave | Deviations | Adjudication |
|---|---|---|
| 1 (4) | D-1 cutaway measured via inline test instead of live session (Wayland input-injection unavailable — honestly documented §3/§9.3, same arithmetic as live marker); D-2 import hygiene (trivial, -D warnings driven); D-3 test consolidation (avoids OnceLock races, plan behavior preserved); D-4 design note (lazy-build ordering, not a defect) | ALL JUSTIFIED. D-1 is an honest measurement limitation, not a fabrication; coexistence verdict rests on live heart/medium/low + measured cutaway slots + structural non-eviction |
| 2 (3) | Gate-violation REGRESSION: GREEN commit 3be96d8 carried clippy::too_many_arguments + fmt violation, committed without re-running gates; measurement limitation (±195 MiB volatility swamps 192 MiB signal); F2 order correction (baseline PNGs captured before code) | JUSTIFIED + REMEDIATED. The regression was a real process failure but fully resolved: code reverted (f5d85bf), gates re-verified green, lesson recorded ("re-run fmt+clippy after ANY signature change"). T1's rejection itself is the honest negative result D-07 demands. Final code state green |
| 3 (3) | T2 literal gate MET but substantive value below adoption threshold → KEEP-AS-IS (plan's own escape clause); T3 ordering already optimal → no-justified-change (Analog 3a verified); Wave-1 number reuse validated via empty diff + fresh re-measurement | JUSTIFIED. Do-not-force-it discipline applied correctly; no silent omission, no fabricated improvement |
| 4 (structural note) | Task 1 declares files=none; outputs committed inside Task 2's gate record | FINE — by design |

## Required Artifacts

| Artifact | Expected | Status | Details |
|---|---|---|---|
| 05-METRICS-runtime-baseline.md | Six §6 measurements + attribution + env metadata | ✓ VERIFIED | Committed 1d96543; complete; raw-sample corroboration |
| 05-METRICS-pixel-eviction.md | T1 before/after + REJECT verdict | ✓ VERIFIED | Committed 828c298; same-window A/B + volatility proof + sha256 parity |
| 05-METRICS-mesh-startup.md | T2/T3 gate verdicts + measurements | ✓ VERIFIED | Committed b417e41; current-HEAD re-measurement + determinism |
| 05-METRICS-phase-gate.md | Consolidated table + RAM verdict evidence | ✓ VERIFIED | Committed c7a8f14; every cell traceable |
| app/src/exterior.rs retained_bytes() | Cache introspection | ✓ VERIFIED WIRED | exterior.rs:301 pub fn retained_bytes; called at exterior.rs:244, ui/mod.rs:463, renderer.rs:421; inline test :337 |
| app/src/main.rs PULSE_MEM_BENCH sampler | Env-gated /proc sampler | ✓ VERIFIED WIRED | main.rs:15 gate + :57 doc; off-by-default proven (default run logs 0 sampler lines) |

## Behavioral Spot-Checks (verifier-run at HEAD)

| Behavior | Command | Result | Status |
|---|---|---|---|
| fmt gate | `cargo fmt --all --check` | exit 0 | ✓ PASS |
| clippy gate | `cargo clippy --locked --workspace --all-targets -- -D warnings` | clean (cache-valid) | ✓ PASS |
| test suite | `cargo test --locked --workspace` | 35 passed / 0 failed / 1 ignored | ✓ PASS |
| Safety grep | grep unsafe/extern C/asm across src | exactly 2 whitelist hits | ✓ PASS |
| Physiology diff | `git diff 8fc0475 HEAD -- MODEL.md simulation/tests/model.rs` | 0 bytes | ✓ PASS |
| Lockfile diff | `git diff 8fc0475 HEAD -- Cargo.lock` | 0 bytes | ✓ PASS |
| Code-state since revert | `git diff f5d85bf HEAD -- . ':(exclude).planning'` | EMPTY | ✓ PASS |
| Dark PNG parity (Wave 2) | diff dark hashes before/after | IDENTICAL (exit 0) | ✓ PASS |
| Light PNG parity (Wave 2) | diff light sha256 before/after | IDENTICAL (exit 0) | ✓ PASS |
| Baseline figure spot-check | grep run-a1.samples | hwm_kib=1242944, rss_kib=892204 = doc §1 | ✓ PASS |
| Git local-only | rev-list count + reflog scan | 0 behind / 102 ahead, no push/reset/force | ✓ PASS |

Capture tests NOT re-run by verifier (Vulkan capture requires the ICD flow per AGENTS.md; Wave 3 ran them at byte-identical code with determinism confirmed — accepted per the byte-identical caveat).

## Anti-Patterns Found

None. Debt-marker scan (TBD/FIXME/XXX/TODO/HACK/PLACEHOLDER/placeholder/coming soon/not yet implemented) across all phase-modified source files: ZERO hits. No stubs, no console-only implementations, no hardcoded-empty data flowing to output. The instrumentation is fully wired (sampler thread, stage markers, retained_bytes returning deterministic sizes).

## The Skeptic's Challenge

**"The RSS numbers and PNG hashes live in uncommitted /tmp artifacts — are the measured claims trustworthy, or transcribed fiction?"**

The evidence HOLDS:
1. Verifier independently read the surviving raw samples: `/tmp/opencode/mem/run-a1.samples` tail shows `hwm_kib=1242944 rss_kib=892204` — exact match to the baseline doc's headline figures. Six run-sample files + ~440 KB run logs exist on disk.
2. Verifier independently REPRODUCED the Wave-2 sha256 identity comparisons from the surviving artifacts (dark-only diff exit 0; light diff exit 0; rerun determinism exit 0) — the doc's "IDENTICAL" verdicts are reproducible, not asserted.
3. The committed metrics docs (D-06-sanctioned transcription authority) carry the figures; the phase discipline explicitly permits transcription from committed metrics docs.
4. The decisive negative results (T1 rejection, ±195 MiB volatility) are internally consistent across three independently committed docs and the git history (revert commit f5d85bf exists with the documented reason).

Residual caveat (WARNING-level, not blocking): /tmp is transient — if those artifacts vanish, the raw corroboration is gone while the committed docs remain. For a future milestone, committing the sha256 listings and sample summaries into the metrics docs would make evidence durable.

**Second challenge: "RAM-02 target missed — is this a failed phase?"** No. ROADMAP SC3 is an explicit OR-clause and the goal sentence itself includes the honest-ceiling alternative. The ceiling is documented with measured evidence (peak 1.24 GB measured across Waves 1/3; steady <= 400 MB demonstrated reachable only for Low/Medium with live measurements), and the phase explicitly refuses to claim success (zero adopted changes, zero reductions claimed, KTX2/f16 left unresolved). That is exactly the D-07 behavior the mission demanded.

## Caveats (passed-with-caveats)

1. **RAM-02 reduction target NOT met** — the phase delivers measurement + honest ceiling, not a memory reduction. Future <= 400 MB work must target the arena/baseline floor (~240–650 MiB gap) or KTX2 (T4), per Wave-2/3 lessons.
2. **Evidence durability** — raw RSS samples / sha256 files are in /tmp (transient); committed docs carry the transcribed figures. Verifier corroborated against surviving artifacts today.
3. **Clippy cache** — Wave-4 clippy ran via fingerprint cache; valid because code is byte-identical to Wave-3's fresh run (verifier confirmed empty diff). A from-scratch clippy compile was not performed.
4. **Wave-2 mid-phase gate violation** — 3be96d8 committed fmt/clippy violations before revert; fully remediated, but it shows the gate discipline briefly lapsed mid-phase. Lesson recorded.
5. **Cutaway coexistence measured deterministically, not via a live section session** — Wayland input-injection unavailable; honest limitation documented (baseline §3/§9.3). The structural OnceLock non-eviction fact + measured slot sizes make the conclusion sound.

## Gaps Summary

No gaps. All 5 ROADMAP success criteria verified with codebase/git/raw-artifact evidence. RAM-01 and RAM-03 delivered; RAM-02 satisfied via the honest-ceiling clause with the reduction target explicitly NOT met. Phase goal achieved as written. Ready to proceed (orchestrator commits this VERIFICATION.md; STATE.md/ROADMAP.md remain orchestrator-owned).

---
_Verified: 2026-12-16T07:32:33Z_
_Verifier: the agent (gsd-verifier)_
