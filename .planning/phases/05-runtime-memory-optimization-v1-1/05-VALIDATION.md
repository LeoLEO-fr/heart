---
phase: 5
slug: runtime-memory-optimization-v1-1
status: draft
nyquist_compliant: false
wave_0_complete: true
created: 2026-12-16
---

# Phase 5 — Validation Strategy + Pre-Execution Plan Review

> Per-phase validation contract for feedback sampling during execution, PLUS the
> goal-backward plan-checker review of 05-01..05-04-PLAN.md (Revision Gate output).
> Convention follows `.planning/phases/02-aggressive-safe-optimization/02-VALIDATION.md`.
> Review basis: HEAD `8d7ad65` (plans committed at 8d7ad65; source anchors verified at
> c6e1d7d == 8d7ad65 — commits c6e1d7d..8d7ad65 are docs-only, no source changed).

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | cargo test (workspace) + criterion 0.8.2 (`asset_decode` bench) + capture parity tests (`#[ignore]`, Vulkan RTX 3060) + /proc RSS sampling |
| **Config file** | existing Cargo.toml `[[bench]] asset_decode`; capture tests `#[ignore]`; no new config (zero new deps proposed phase-wide) |
| **Quick run command** | `cargo test --locked --workspace` (~2 s unit gates) |
| **Full suite command** | `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace` |
| **Measurement command** | `PULSE_MEM_BENCH=1 cargo run --locked --workspace --release` (env-gated in-process sampler, D-03) + external 1 Hz `/proc/<pid>/status` loop under Hyprland |
| **Bench parity command** | `cargo bench --locked asset_decode` → prints `Indices: 2,400,000` (must stay constant; asset_decode.rs:35) |
| **Visual gate** | `SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored` sequential, parity 0.001, both themes + PNG sha256 comparison (D-08; Pitfall 1: parity gate is particle-only) |
| **Estimated runtime** | ~2 s unit gates; capture runs minutes; each RSS measurement run minutes (sequential/isolated per D-03) |

---

## Sampling Rate

- **After every task commit:** `cargo test --locked --workspace` (+ fmt/clippy before commit). Bench parity re-run after any exterior.rs/decode-path-adjacent task (waves 2-3).
- **After every wave touching renderer/geometry:** full capture gate — sequential, both themes, PLUS direct PNG sha256 before/after (never concurrent with physics edits, Pitfall 6).
- **RSS measurement sampling:** external 1 Hz sampler per D-03 for authoritative figures; in-process VmRSS sampler (PULSE_MEM_BENCH=1, ~250 ms) for stage-boundary resolution; VmHWM only for peak (Pitfall 2).
- **Before `/gsd-verify-work`:** full suite green at phase-end HEAD + 05-METRICS-phase-gate.md committed.
- **Max feedback latency:** ~2 s (unit gates); capture/bench/RSS runs are wave-gate, not per-task.

---

## Per-Task Verification Map

Canonical task IDs: 05-01-1..2, 05-02-0..2, 05-03-0..2, 05-04-1..2 — 10 rows.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 05-01-1 | 01 | 1 | RAM-01, RAM-03 | T-05-01, T-05-SC | Stage markers + PULSE_MEM_BENCH sampler (cfg(unix), off-by-default) + retained_bytes(); zero unsafe (whitelist mobile.rs:19 / lib.rs:63 untouched); VmRSS not VmHWM for stages (Pitfall 2); sampler never touches Gpu/wgpu (Pitfall 3) | unit + smoke | `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace` + inline parser/gate tests | ✅ exterior.rs/renderer.rs/ui/mod.rs/main.rs exist | ⬜ pending |
| 05-01-2 | 01 | 1 | RAM-01, RAM-03 | T-05-02, T-05-03 | Baseline RE-MEASURED on main HEAD (NOT cb15ce4's 944 MB/1.29 GB — D-02); six §6 items + env metadata + CUDA ~18 GB contamination note; numbers transcribed from actual sampler output (D-06) | doc + measurement | `git diff HEAD -- MODEL.md simulation/tests/model.rs` empty; Cargo.lock unchanged; safety grep whitelist-only; doc content check | ❌ → 05-METRICS-runtime-baseline.md created by this task | ⬜ pending |
| 05-02-0 | 02 | 2 | RAM-02 | T-05-06 | D-12 gate: T1 targeting confirmed from measured breakdown (pixel retention >= ~192 MiB or 384 MiB coexistence) BEFORE any code edit; NOT MET → documented negative result, no code change | doc (read-only gate) | gate verdict written into 05-METRICS-pixel-eviction.md citing baseline-doc figures | ❌ → depends on 05-METRICS-runtime-baseline.md | ⬜ pending |
| 05-02-1 | 02 | 2 | RAM-02, RAM-03 | T-05-04 | Evictable active-variant pixel table on Gpu (Analog 1b REUSE, lock-free Option slots, take()/reset at prepare identity check, key (Realism, cutaway) NOT mode — Pitfall 6); decode_path()/HEART_FULL byte-identical; Low path untouched; zero unsafe/deps | unit + bench | `cargo test --locked --workspace` (new eviction tests) + `cargo bench --locked asset_decode` → `Indices: 2,400,000` | ✅ exterior.rs:98-101 / renderer.rs:193,400-412,417 verified at HEAD | ⬜ pending |
| 05-02-2 | 02 | 2 | RAM-02, RAM-03 | T-05-05, T-05-06 | Before/after VmRSS+VmHWM adjacent in-session, sequential/isolated, realism pinned (Pitfall 9); capture parity 0.001 both themes + PNG sha256; adopt ONLY if steady improvement >= 5% and consistent, else revert + documented negative result (D-07/D-12-style) | capture + measurement + doc | capture gate sequential both themes + PNG hash compare + `cargo test --locked --workspace` | ❌ → 05-METRICS-pixel-eviction.md created by this task | ⬜ pending |
| 05-03-0 | 03 | 3 | RAM-02 | T-05-10 | D-12 gates: T2 (mesh >= ~40 MiB retained) and T3 (staging/intermediates dominate peak, §6 item 4) confirmed from baseline doc BEFORE code edits; unmet → documented negative results | doc (read-only gate) | T2/T3 verdicts written into 05-METRICS-mesh-startup.md citing measured figures | ❌ → depends on baseline doc | ⬜ pending |
| 05-03-1 | 03 | 3 | RAM-02, RAM-03 | T-05-08 | T2 mesh eviction applies the 05-02 pattern if gate MET; mesh_clone (exterior.rs:103-108) stays the SOLE transient duplicate (Analog 2a verify-only); HEART_FULL/decode_path byte-identical | unit + bench | `cargo test --locked --workspace` + `cargo bench --locked asset_decode` parity constant | ✅ exterior.rs:94-97,103-108 verified at HEAD | ⬜ pending |
| 05-03-2 | 03 | 3 | RAM-02, RAM-03 | T-05-09, T-05-10 | T3 ordering/drop discipline ONLY if gate MET; no wgpu-pooling assumption locked without measurement (A2, MEDIUM confidence); usage flags + TexelCopyBufferLayout intact; peak VmHWM before/after; adopt >= 5% gate or revert | capture + measurement + doc | capture gate both themes + PNG sha256 + workspace tests + MODEL.md diff empty | ❌ → 05-METRICS-mesh-startup.md created by this task | ⬜ pending |
| 05-04-1 | 04 | 4 | RAM-01, RAM-02, RAM-03 | T-05-13 | Fresh gates at phase-end HEAD (D-09); safety grep EXACTLY whitelist (D-04); MODEL.md + model.rs diff empty vs phase start (D-05); git state recorded, local-only (D-10); Cargo.lock byte-identical vs phase start (zero new deps) | full suite + grep + git | three cargo gates exit 0 + safety grep + diffs empty | ✅ invariants checkable at HEAD | ⬜ pending |
| 05-04-2 | 04 | 4 | RAM-01, RAM-02, RAM-03 | T-05-12, T-05-14 | Consolidated before/after table transcribed from committed metrics docs only (D-06); RAM verdict evidence incl. honest-ceiling clause iff <= 400 MB unreachable (D-07); ROADMAP path discrepancy flagged for orchestrator | doc + full suite | doc content check + gates re-run after doc commit | ❌ → 05-METRICS-phase-gate.md created by this task | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

There is NO Wave 0 plan in this phase. The research's Wave 0 gaps (stage-marker
instrumentation, retained-bytes helper, baseline re-measurement) are delivered by
**05-01 (Wave 1)** and consumed by waves 2-4 through `depends_on` ordering — so the
prerequisite chain is enforced structurally, not by a separate Wave 0 plan.
`wave_0_complete: true` reflects: existing cargo/criterion/capture infrastructure +
the 05-01 instrumentation closing the RAM-01 prerequisite before any delta claim.

- [x] Existing cargo test + criterion bench + capture parity infrastructure covers all requirements
- [x] Stage-marker tracing + RSS sampler + retained_bytes() created by 05-01-1 (Wave 1) — gates waves 2-4 via depends_on
- [x] Baseline re-measurement (D-02 prerequisite) created by 05-01-2 before any optimization gate (D-12)

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Live-process RSS measurement (startup VmHWM + steady VmRSS under Hyprland) | RAM-01 | Windowed process memory requires the real binary + /proc sampling (D-03); not unit-testable | External 1 Hz sampler loop + `PULSE_MEM_BENCH=1` staged run; transcribe actual output into metrics doc (D-06) |
| Before/after RSS reduction per wave | RAM-02 | Measurement, not test | Adjacent in-session pairs, sequential/isolated, realism pinned; >= 5% adopt gate or documented revert |
| Visual sanity of PNGs beyond numeric parity | RAM-03 | 0.001 parity gate is particle-only (Pitfall 1); texture/vertex changes need human review | Run capture both themes, inspect `target/*.png` + sha256 comparison |
| wgpu staging-buffer / decode-intermediate anatomy (§6 item 4) | RAM-02 | Device-managed semantics, MEDIUM confidence (A2) | Measure the first-High-load transient; do NOT lock pooling assumptions without measurement |

*All other phase behaviors have automated verification (cargo test/bench/grep/git gates).*

---

## Plan Review Verdicts (goal-backward, Revision Gate)

### 05-01-PLAN.md — Wave 1 — **PASS**
- 2 tasks, 5 files (within scope budget). Files/action/verify/done all present; TDD task has behavior tests.
- Requirements RAM-01+RAM-03 in frontmatter; Task 2 delivers all six §6 measurements, env metadata, CUDA contamination note (D-03), coexistence verdict, top-consumer attribution table.
- D-02 honored explicitly ("NOT the experiment-branch 944 MB/1.29 GB"); D-04 whitelist untouched; D-06 no invented numbers; D-12 instrumentation-before-targeting.
- Key links wired: sampler→/proc/self/status (VmRSS per Pitfall 2), stage markers→tracing convention (ui/mod.rs:130,158,160,231 — verified), retained_bytes→OnceLock slots (exterior.rs:94-101 — verified) with blood.rs:54-59 storage_bytes pattern (verified).
- ROADMAP path discrepancy handled correctly: writes to the REAL dir `05-runtime-memory-optimization-v1-1` and flags the ROADMAP wording for the orchestrator.

### 05-02-PLAN.md — Wave 2 — **PASS (with flags)**
- 3 tasks (0 gate + 2 implementation), 3 files. Dependency on 05-01 correct; sequential ordering enforced (shares exterior.rs/renderer.rs with 05-01 and 05-03).
- MET/NOT-MET gate (Task 0) is measurable: metric = retained-bytes pixel figures + coexistence answer from 05-METRICS-runtime-baseline.md items 3/4; verdict written BEFORE any code edit; documented fallback on NOT MET (no silent omission).
- Analog 1b REUSE (renderer.rs:193 vessels Option slots + :400-412 take() eviction + :417 get_or_insert_with — all verified at HEAD) with the deliberate difference (evict on ANY (level,cutaway) change) noted. Lock-free route avoids the new-sync-primitive justification burden.
- decode_path()/HEART_FULL byte-identical preserved (exterior.rs:176-179, :94 verified); bench parity constant proven; Low path untouched (exterior.rs:190-200 blank 1×1 verified).
- D-08 capture parity + direct PNG sha256 both themes; D-12-style >= 5% adopt gate with revert-on-regression.
- Flag F2: "before" PNGs for the sha256 comparison must be captured BEFORE Task 1's code lands — the plan does not state this explicitly.

### 05-03-PLAN.md — Wave 3 — **PASS (with flags)**
- 3 tasks (0 gates + 2 conditional implementation), 3 files. Depends on 05-01 AND 05-02 — correct, since T2 reuses the pattern landed in 05-02 and shares the same files.
- T2/T3 gates measurable from baseline doc: T2 = retained-bytes mesh >= ~40 MiB across visited variants (§6 item 3); T3 = §6 item 4 staging/intermediate anatomy. Negative-result fallback documented, never fabricated (D-07).
- Analog 2a/3a verify-only discipline correct: mesh_clone (exterior.rs:103-108, verified) is the sole transient duplicate; no wgpu-pooling assumption locked without measurement (A2 MEDIUM confidence handled honestly).
- Capture gate + PNG hash comparison for upload-path changes; physiology/MODEL.md checks present.

### 05-04-PLAN.md — Wave 4 — **PASS**
- 2 tasks, 1 file. Depends on 05-02+05-03 (05-01 transitively). Fresh gates at phase-end HEAD; safety grep exactly whitelist; MODEL.md/model.rs diff empty; git state + Cargo.lock invariants; consolidated measured table with every cell traced to a committed metrics doc.
- D-07 honest-ceiling clause explicitly required when <= 400 MB is unreachable — research's own floor estimate (~450-650 MB peak possible) is treated as an ESTIMATE, only measured numbers may be claimed. This is the correct handling of ROADMAP success criterion 3.
- Orchestrator-owned files respected: never writes STATE.md/ROADMAP.md; ROADMAP path flag deferred to orchestrator (D-11).

---

## ROADMAP Success-Criterion Mapping (Phase 5)

| # | Criterion | Covering plan/task | Status |
|---|-----------|--------------------|--------|
| 1 | Baseline RE-MEASURED on main (not cb15ce4), per-stage breakdown, top consumers, env metadata, isolation, CUDA note, recorded in metrics doc | 05-01 Task 2 (all six §6 items; real dir `05-runtime-memory-optimization-v1-1`; discrepancy flagged) | COVERED |
| 2 | Each wave targets measured top consumers (leads not conclusions), measured before/after per wave, capture parity gate both themes for renderer/geometry changes | 05-02 Tasks 0-2, 05-03 Tasks 0-2 (D-12 gates + >= 5% adopt gates + capture + PNG sha256) | COVERED |
| 3 | Peak VmHWM <= 400 MB OR documented honest ceiling with measured evidence | Measured in 05-02/05-03 before/after VmHWM; ceiling clause enforced in 05-04 Task 2 (D-07) | COVERED (outcome measurement-dependent by design — the criterion itself allows the ceiling) |
| 4 | Zero new unsafe/FFI/asm beyond exact whitelist (mobile.rs:19 + lib.rs:63) | Safety grep in every plan's verify; fresh grep in 05-04 Task 1; whitelist lines verified at HEAD (:19 and :63 exact) | COVERED |
| 5 | Physiology intact + gates green + phase-gate record + VERIFICATION.md evidence; Cargo.lock committed; --locked --workspace; local commits only | 05-04 Tasks 1-2 (MODEL.md diff, assertions, gates, lockfile, git state); every cargo command in all plans carries --locked/--workspace; SUMMARY.md per plan; orchestrator-owned files untouched | COVERED |

Phase goal ("runtime peak RSS measured stage-by-stage on main and reduced toward
<= 400 MB max, with measured before/after and honest ceiling if unreachable") is
collectively achieved by 05-01 (measurement authority) → 05-02/05-03 (conditional
reduction with adopt/revert discipline) → 05-04 (consolidated evidence for VERIFICATION).

## Requirement Coverage (RAM-01/02/03)

| Req | Plans (frontmatter) | Delivering tasks | Acceptance criteria present |
|-----|--------------------|------------------|-----------------------------|
| RAM-01 | 05-01, 05-04 | 05-01 Task 2 (baseline + breakdown + attribution); 05-04 Task 2 (evidence) | ✅ six §6 items, env metadata, coexistence answer |
| RAM-02 | 05-02, 05-03, 05-04 | 05-02 Tasks 1-2, 05-03 Tasks 1-2 (measured reductions), 05-04 Task 2 (ceiling clause) | ✅ before/after per change, >= 5% gates, honest ceiling |
| RAM-03 | all four | safety grep + MODEL.md diff + gates + capture parity in every wave; fresh at 05-04 Task 1 | ✅ whitelist exact, tests never weakened, parity preserved |

PROJECT.md cross-check: no Phase-5-relevant requirement dropped; SAFETY-01/VER-01
("all phases", ongoing) are re-proven by 05-04 Task 1. EXP-01/02 belong to Phase 4 — not flagged.

---

## Source Anchor Verification (HEAD 8d7ad65, spot-checked)

All load-bearing file:line references cited by the plans are REAL at HEAD. Note: the
plans were verified at c6e1d7d; commits c6e1d7d..8d7ad65 are docs-only (no source
changed), so anchors hold at 8d7ad65.

| Cited anchor | Verified at HEAD | Notes |
|--------------|------------------|-------|
| exterior.rs:94-97 mesh OnceLocks (HEART_FULL, CUTAWAY_FULL, CUTAWAY_MEDIUM, OVERVIEW_MESH) | ✅ exact | `OnceLock<(Mesh, [&'static [u8]; 3])>` / `OnceLock<Mesh>` |
| exterior.rs:98-101 pixel OnceLocks (HIGH_HEART_PIXELS, HIGH_CUTAWAY_PIXELS, CUT_MEDIUM_PIXELS, OVERVIEW_PIXELS) | ✅ exact | all `[RgbaImage; 3]`, never evictable |
| exterior.rs:103 mesh_clone | ✅ exact | sole transient duplicate |
| exterior.rs:176-179 decode_path() | ✅ exact | bench entry point; user's "~:239" note actually refers to the upload loop at :239 (`array::from_fn(|i| upload_texture(...))`) — both real |
| exterior.rs:181 load(); :190-200 Low path blank 1×1 textures | ✅ | Low branch verified |
| exterior.rs:213/217/221/230 get_or_init pixel population | ✅ | verified in load() body |
| exterior.rs:243+ inline asset tests (full_detail_asset asserts 800_000*3 indices) | ✅ exact | matches bench constant 2,400,000 |
| renderer.rs:127-128 struct Model { cutaway, level } | ✅ exact | variant key source |
| renderer.rs:135 Model::new | ✅ exact | (05-02's cite is correct; PATTERNS.md says :145 — docs drift only) |
| renderer.rs:193 `vessels: [Option<Geometry>; 2]` | ✅ exact | Analog 1b source |
| renderer.rs:398-412 prepare identity check + `g.model.take()` + `g.vessels = [None, None]` | ✅ | plan cites :399 for get_mut (actual :398) — off-by-one cosmetic |
| renderer.rs:417 `get_or_insert_with` lazy vessel build | ✅ exact | |
| renderer.rs:37 Geometry::new consumes Mesh by value | ✅ exact | Analog 2a |
| renderer.rs:529 assert_parity (particle-only, 0.001) | ✅ exact | Pitfall 1 confirmed |
| ui/mod.rs:129-130 Atlas::build + debug!; :139 Blood::new; :158/:160 info!/debug!; :236-238 cutaway = mode==1 && realism != Low | ✅ | tracing convention verified |
| asset_decode.rs peak_rss_kib (reads VmHWM) + `Indices:` println | ✅ | println at :35 (plans cite :26-33/:31-32 — minor drift); VmHWM→VmRSS adapt per Pitfall 2 correctly prescribed |
| capture.rs:8,11,33,36 env-gate idiom; :84-126 variant matrix (realism per screen) | ✅ | env gates exact; matrix loop at ~:120-126 |
| config.rs:39 PULSE_CPU gate | ✅ exact | |
| blood.rs:54 storage_bytes() | ✅ exact | retained_bytes() adaptation pattern |
| realism.rs:23-33 default High on >4 threads | ✅ | Pitfall 9 confirmed |
| anatomy/src/mesh.rs:7-11 Vertex = 4×[f32;4] = 64 B; :220-221 reserve_exact | ✅ | size arithmetic basis |
| Unsafe whitelist: mobile.rs:19 + lib.rs:63 ONLY | ✅ exact | grep across app/src finds exactly these two |
| Zero RwLock/Mutex in workspace | ✅ confirmed | grep empty — PATTERNS "No Analog Found" claim holds; lock-free Gpu route avoids the burden |

---

## Blockers / Flags

### BLOCKERS: 0

No blocker found. All requirements covered, dependency graph acyclic and wave-consistent
(wave = max(deps)+1 throughout), every task has files/action/verify/done, key links wired,
scope within budget (≤3 tasks/plan, ≤5 files/plan), no scope-reduction language detected
(conditional T2/T3 and KTX2/f16 deferral are measurement-gated per D-12/research discretion,
not silent simplification), no locked decision contradicted, no deferred idea included.

### FLAGS: 6 (quality issues — execution may proceed)

1. **[F1 · dependency/docs] ROADMAP path discrepancy.** ROADMAP success criterion 1 names
   `.planning/phases/05-runtime-memory-optimization/05-METRICS-runtime-baseline.md` but the
   real phase dir is `05-runtime-memory-optimization-v1-1`. Plans handle it CORRECTLY (write
   to the real dir; flag in 05-01 Task 2 and 05-04 Task 2). The ORCHESTRATOR must fix the
   ROADMAP wording after execution (ROADMAP is orchestrator-owned, D-11).
2. **[F2 · executability] 05-02 PNG "before" capture not explicitly ordered.** Task 2 compares
   PNG sha256 before/after, but the "before" PNGs must be captured BEFORE Task 1's eviction
   code lands. Fix hint: add "capture baseline PNGs (both themes) prior to Task 1 commit" to
   05-02 Task 1's action, or capture from the pre-change HEAD in Task 2.
3. **[F3 · docs drift, cosmetic] Minor line-reference drift:** PATTERNS.md cites Model::new at
   renderer.rs:145 (actual :135 — 05-02's cite is correct); asset_decode.rs `Indices:` println
   at :35 (plans cite :26-33); renderer.rs get_mut at :398 (plan cites :399). Executor resolves
   via grep; no action needed beyond awareness.
4. **[F4 · gate precision] 05-02 Task 0 threshold ambiguity.** ">= ~192 MiB pixel retention" is
   satisfiable by a SINGLE-variant session, which does not distinguish T1's −192 vs −384 value.
   Fix hint: state which baseline session's figures prove coexistence (item 3's variant-visiting
   run) vs single-variant retention; the gate's OR-form is acceptable either way.
5. **[F5 · ordering nit] 05-04 Task 1 records git state whose destination (the phase-gate doc)
   is written by Task 2.** Harmless (same plan, sequential), but the executor should write the
   recording into 05-METRICS-phase-gate.md as part of Task 2's consolidation.
6. **[F6 · verify strength] Gate-task `<automated>` checks are doc-content assertions, not
   executable commands** (05-02 Task 0, 05-03 Task 0). Acceptable for read-only gates; suggested
   improvement: add a concrete `grep`/file-existence command to each gate's verify.

### Nyquist compliance (Dimension 8)

- 8e VALIDATION.md existence: was MISSING at review time → resolved by creating this document
  (this is the phase's validation artifact per the 02-* precedent).
- 8a automated verify: all 10 tasks carry `<automated>` content; no `MISSING` references;
  Wave 0 gaps closed by 05-01 with depends_on ordering (8d PASS).
- 8b latency: no watch-mode flags; capture/bench/RSS runs are wave-gate (minutes) — acceptable,
  D-08 mandates them; unit feedback ~2 s.
- 8c sampling continuity: every wave has ≥2/3 consecutive tasks with automated verify (all tasks
  do). PASS.
- `nyquist_compliant` left `false` pending the verifier's sign-off (02 precedent).

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave-dependency coverage (10 rows mapped)
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 prerequisites covered by 05-01 (Wave 1) with depends_on enforcement
- [x] No watch-mode flags
- [x] Feedback latency < 2 s (unit gates); measurement/capture runs are wave-gate by design
- [x] Source anchors verified at HEAD 8d7ad65 (load-bearing cites all real)
- [x] Locked decisions D-01..D-12: every one has an implementing task or verify step
- [x] Deferred ideas (E-01/E-04, physiology changes, remote sync, test weakening): absent from all plans
- [ ] No scope-reduction language ("v1"/"static for now"/"future enhancement") in any task action
- [ ] `nyquist_compliant: true` — verifier owns this sign-off; left false

**Approval:** {pending — orchestrator may proceed to execution; `/gsd-verify-work` owns Nyquist sign-off}

---

## Final Verdict: PROCEED TO EXECUTION

0 blockers, 6 flags. The four plans collectively achieve the Phase 5 goal: 05-01 produces
the measurement authority (D-02/D-12 re-measure before any targeting), 05-02/05-03 deliver
measurement-gated reductions with adopt/revert discipline and capture+PNG gates, 05-04
consolidates honest evidence (incl. the D-07 ceiling clause) for VERIFICATION.md.

**Top thing the executor must not miss:** capture the baseline PNGs (both themes) BEFORE
05-02 Task 1's eviction code lands — without a real "before" artifact the sha256 regression
comparison (D-08/Pitfall 1) is vacuous. Second: never commit any optimization before
05-METRICS-runtime-baseline.md exists (D-12 gates precede optimization).

**Orchestrator follow-ups (post-execution):** fix ROADMAP criterion-1 path wording
(`05-runtime-memory-optimization` → `05-runtime-memory-optimization-v1-1`); STATE.md/ROADMAP.md
remain orchestrator-owned throughout (D-11).