# 05-METRICS-phase-gate.md - Phase 5 phase-gate record (Wave 4) + consolidated measured table + RAM verdict evidence

**Plan:** 05-04 (Wave 4, final) · **Requirements:** RAM-01, RAM-02, RAM-03 · **Branch:** main @ ac94121491bfa6308eaed8d857f965c4d92083a9 · **Date:** 2026-12-16

> Every number below is MEASURED at the recorded HEAD or transcribed verbatim from a committed metrics doc (D-06). No invented baselines. Negative results (rejected/reverted waves) are included verbatim — Phase 2 precedent style. This record exists so the orchestrator can produce VERIFICATION.md solely from committed docs.

---

## 0. Environment metadata (D-03 / D-06 / Pitfall 8)

| Item | Value |
|---|---|
| Phase-end HEAD | ac94121 (docs-only since Wave-3 state 5d361b8 — verified: `git diff 5d361b8 HEAD --stat -- . ':(exclude).planning'` EMPTY) |
| Phase-start anchor | 8fc0475 (main frozen for v1.1 per 05-CONTEXT; all Phase-5 commits since are listed in §4) |
| rustc / cargo | 1.99.1 (58cf8f9c3 2026-10-13) / 1.99.1 (5f94df478 2026-08-27) |
| GPU | NVIDIA GeForce RTX 3060, driver 620.85.02, Vulkan backend |
| Global rustflags | `-C target-cpu=native -C code-model=small` (~/.cargo/config.toml) — **recorded, NOT altered** (Pitfall 8); every wave's before/after pairs shared these flags |
| CUDA-engine contamination (D-03) | Resident strata CUDA inference engine (~18 GB RSS) present during every measurement window; recorded in every wave's env block. It does NOT enter the target process's own per-process VmRSS/VmHWM. |
| Wave-4 app launches | NONE — Wave 4 is docs + gates only; no code change since 5d361b8, so Wave-1/3 measurements remain valid at ac94121 (code byte-identical, verified above) |

---

## 1. Fresh invariant gates at phase-end HEAD (D-09)

Run fresh at ac94121 (2026-12-16):

| Gate | Command | Result |
|---|---|---|
| fmt | `cargo fmt --all --check` | **exit 0** (no diff output) |
| clippy | `cargo clippy --locked --workspace --all-targets -- -D warnings` | **exit 0**, no warnings (satisfied via fingerprint cache — source unchanged since Wave 3's fresh run at 5d361b8, code byte-identical to ac94121) |
| test | `cargo test --locked --workspace` | **exit 0** — 11 test binaries, **35 passed, 0 failed, 1 ignored** (the ignored test is the `#[ignore]` capture test, excluded per AGENTS.md; it was run separately in Wave 3 at the identical code state — see §5) |

Re-run after the docs commit (Task 2 verify): see §8 final gate line.

**Capture tests (D-08):** renderer/geometry were NOT changed by any adopted wave (T1 landed at 3be96d8 but was REVERTED at f5d85bf; T2/T3 landed no code). Wave 3 ran the capture suite at 5d361b8 (byte-identical code to ac94121) with dark/light sha256 determinism confirmed IDENTICAL across re-runs (05-METRICS-mesh-startup.md §4c) — capture parity preserved by construction; no fresh capture needed at Wave 4 (no code change).

---

## 2. Safety invariant (D-04)

Fresh grep at ac94121 over `anatomy/src simulation/src app/src` for `unsafe | extern "C" | asm!`:

```
app/src/ui/mobile.rs:19:    let view = unsafe { window.ui_view.cast::<objc2_ui_kit::UIView>().as_ref() };
app/src/lib.rs:63:#[unsafe(no_mangle)]
```

**EXACTLY the whitelist** — app/src/ui/mobile.rs:19 + app/src/lib.rs:63 (parallel-session-owned, never touched by Phase 5). Zero new unsafe/FFI/asm anywhere. Counting GlobalAlloc not introduced (rejected — needs unsafe impl).

---

## 3. Physiology contract (D-05)

- `git diff 8fc0475 HEAD -- MODEL.md simulation/tests/model.rs` -> **EMPTY** (byte-identical vs phase start).
- Assertions intact in simulation/tests/model.rs: `assert_eq!(p.output(), 5.04)` (line 6), `assert!((s - 120.).abs() < 0.001 && (d - 80.).abs() < 0.001)` (line 9) — 5.04 L/min + 120/80 mmHg unchanged, tests green.
- No test weakened or deleted anywhere in the phase (Wave-2's T1 test additions were reverted together with the code; no removals).

---

## 4. Git state (D-10) + Cargo.lock (D-09)

| Item | Value |
|---|---|
| Branch / HEAD | main @ ac94121491bfa6308eaed8d857f965c4d92083a9 |
| vs origin/main | **0 behind, 99 ahead** (`git rev-list --left-right --count origin/main...HEAD` = `0 99`) — ahead is EXPECTED (D-10: no remote sync) |
| Remote pushes | **NONE** — all Phase-5 commits are LOCAL (no push, no force-push, no reset, no clean, no stash) |
| Working tree | clean (`git status --short` empty) |
| Cargo.lock | `git diff 8fc0475 HEAD -- Cargo.lock` -> **EMPTY** — byte-identical vs phase start; **zero new deps landed**. KTX2/f16 were measurement-gated last resorts (D-15) and were NOT adopted — no written justification cleared them this phase; recorded as unresolved options (§6 RAM-02). |
| Phase commits (23 since 8fc0475, atomic per task) | 7f5c4fe, 125eaa6, ac4e343, c8b3fc7, c6e1d7d, 8d7ad65, e18917b (docs) | 60f56e8 (test RED), 9fdd792 (feat GREEN), 030b7d4 (test ext), 1d96543 (docs baseline) | 4ebf8e7, aefe4ea (state) | f624887 (gate verdict), 6d2c552 (test RED), 3be96d8 (feat T1), f5d85bf (revert T1), 828c298 (docs rejection), 57eca53 (SUMMARY) | 5d361b8 (state) | b417e41 (docs T2/T3 verdicts), 4f533c7 (SUMMARY), ac94121 (state) |

---

## 5. Consolidated measured before/after table (D-06 — every cell traceable)

Code-state note: Wave 2's T1 was REVERTED (f5d85bf) and Wave 3 landed no code, so the code at ac94121 is byte-identical to the state Wave 1 measured (verified: diff 5d361b8..HEAD non-docs EMPTY; Wave-3 doc §0 verified diff vs aefe4ea EMPTY). All RSS figures below come from sequential/isolated release-binary runs under the recorded env (§0).

| Wave | HEAD | Code state | Startup VmHWM (peak) | Steady VmRSS | Change vs prior | Source doc (commit) |
|---|---|---|---|---|---|---|
| 1 baseline | 9fdd792/030b7d4 | instrumentation added | **1,242,944-1,245,536 kB** (4 runs a1/a2/a3/e) | **892,204-955,148 kB** (871-933 MiB) | baseline (main re-measure, D-02 — NOT cb15ce4 944 MB/1.29 GB) | 05-METRICS-runtime-baseline.md (1d96543) §1 |
| 1 per-stage | a1 | — | peak 1,242,944 kB | steady 892,204 kB | transient above steady **+342.5 MiB**; stage jumps: atlas-build +296.8 MiB, Gpu::new +307.3 MiB, exterior decode/upload +482.0 MiB (peak +562,544 kB over prior stage) | 05-METRICS-runtime-baseline.md §2/§4 |
| 2 post-T1 (same-window A/B) | 3be96d8 vs aefe4ea | evictable pixel table | OLD 1,458,512 / NEW 1,458,552 kB | OLD **1,114,968** / NEW **1,131,204** kB | **+16,236 kB (~+1.4%) = noise**; single-variant delta ~ 0 by design; variant-visiting peak: OLD 1,392,680 / NEW 1,383,064 kB VmHWM — **NO reduction** | 05-METRICS-pixel-eviction.md §3b/§4 |
| 2 volatility proof | aefe4ea (same binary, two times) | — | — | 914,756 kB (06:38) vs **1,114,968 kB** (09:57) | **+/-195 MiB (200,212 kB) environmental swing** for identical code — RSS cannot resolve the 192 MiB signal | 05-METRICS-pixel-eviction.md §3b |
| 2 outcome | f5d85bf | T1 REVERTED | — | — | **REJECTED at adoption gate** (RSS ~0% < 5%; inconsistency; GREEN-commit fmt/clippy violations); reverted to pre-change OnceLock state | 05-METRICS-pixel-eviction.md §6; commits 828c298/f5d85bf |
| 3 post-T2/T3 | 5d361b8 | NO code change (T2 keep-as-is, T3 no-justified-change) | **1,241,332 kB** | **893,240-893,384 kB** | transient above steady **348,092 kB ~ 340 MiB**; corroborates Wave 1 (peak 1.24 GB, steady ~893 MiB) | 05-METRICS-mesh-startup.md §4a (b417e41) |
| 3 bench parity | 5d361b8 | — | bench VmHWM 104,336 kB | — | Indices: 2,400,000 unchanged (Wave 2 recorded 104,340 kB — identical); decode_path()/HEART_FULL byte-identical | 05-METRICS-mesh-startup.md §4b |
| 3 capture parity | 5d361b8 | — | — | — | dark+light 11 PNGs each; sha256 IDENTICAL across re-run (deterministic); parity preserved by construction (no renderer/geometry change) | 05-METRICS-mesh-startup.md §4c |
| 4 phase-end | ac94121 | docs-only since 5d361b8 (verified §0) | (no new app launch — Wave 4 is docs+gates; measurements carry over from byte-identical code state) | — | gates green fresh (§1); all invariants (§2-§4) proven | this doc |

**Wave-2 negative result, verbatim (Phase 2 precedent style):** T1 pixel eviction reduces RETAINED cache bytes by 192 MiB (proven by unit test + retained_bytes) but measured RSS does NOT improve >= 5%: single-variant ~ 0% (active pixels retained by design), variant-visiting peak unchanged (arena transients dominate; freed pages not returned to the OS). The 192 MiB signal is buried under +/-195 MiB environmental volatility. Additionally the GREEN commit carried clippy/fmt violations. **REJECT -> REVERTED (f5d85bf).**

**Wave-3 negative/marginal results, verbatim:** T2 mesh eviction — worst-case saving ~ 35-40 MiB (inactive variant only), < 5% of steady, RSS-unresolvable, zero single-variant benefit -> **KEEP-AS-IS**. T3 startup ordering/drop — discipline already optimal (Analog 3a verified: sequential decode->upload->drop, transients dropped, lazy get_or_init); per-upload overlap unresolvable at 250 ms -> **NO JUSTIFIED CHANGE**.

---

## 6. RAM verdict evidence

### RAM-01 — runtime RSS baseline measured on main: **DELIVERED**

Evidence: 05-METRICS-runtime-baseline.md (committed 1d96543), re-measured on **main HEAD 9fdd792/030b7d4 — NOT the experiment-branch cb15ce4 figures** (D-02 honored; the 944 MB / 1.29 GB experiment-branch numbers appear nowhere as a baseline):

- Startup VmHWM 1,242,944-1,245,536 kB; steady VmRSS 892,204-955,148 kB (4 sequential High-heart release runs, spread 0.2% peak / ~7% steady arena variance).
- Per-stage breakdown (§2): process start 6 MiB -> wgpu adapter +54 MiB -> atlas build +296.8 MiB -> Gpu::new +307.3 MiB -> exterior decode/upload peak 1,242,944 kB -> post-model drop -> UI steady 892,204 kB (rock-stable).
- All six §6 mandatory measurements answered (startup/steady, per-stage, coexistence, first-High transient, CPU-vs-GPU split, allocator headroom).
- Top-consumer attribution (§8): #1 startup-transient ARENA retention (~250-600 MiB), #2 HIGH_*_PIXELS (192 MiB/variant, 384 MiB worst case), #3 wgpu/eframe baseline floor (~240-310 MiB), #4 mesh OnceLocks (~35-39 MiB/variant), #5 touched rodata, #6 blood+atlas, #7 GPU-side = 0 RSS (device-local VRAM absent from RSS — A1 corroborated).
- Variant coexistence ANSWERED: both High pixel sets coexist in variant-visiting sessions; worst-case retained 478,463,540 B = 456.3 MiB (F4 gate naming satisfied — which session/measurement proves it is stated explicitly).
- Wave-3 fresh re-measurement at 5d361b8 corroborates (peak 1,241,332 kB, steady 893,240 kB).

### RAM-02 — reduce steady/peak RSS to <= 400 MB max: **TARGET NOT MET — HONEST CEILING DOCUMENTED (D-07)**

Measured reductions per adopted change with >= 5% gate verdicts:

| Change | Measured result | >=5% gate | Adopted? |
|---|---|---|---|
| T1 pixel eviction | single-variant steady +1.4% (noise, ~ 0% by design); variant-visiting peak unchanged; consistency FAIL (+/-195 MiB volatility) | **FAIL** | **NO — REJECTED, REVERTED (f5d85bf)** |
| T2 mesh eviction | worst-case ~35-40 MiB saving, < 5% of steady, RSS-unresolvable, zero single-variant benefit | **FAIL** | **NO — KEEP-AS-IS** |
| T3 startup ordering/drop | ordering already optimal; no measured overlap to fix | N/A (no lever) | **NO — NO JUSTIFIED CHANGE** |

**Zero adopted code changes landed -> zero measured RSS reductions to claim.** No fabricated improvement exists.

**Honest-ceiling clause (D-07), measured figures only:**

- **<= 400 MB PEAK is NOT reachable on current main.** Measured peak VmHWM: **1.24 GB** (1,241,332-1,245,536 kB across Waves 1/3). The binding constraint is unreachable while any 4096^2 decode occurs: the transient above steady is ~340-342.5 MiB stacked on image-crate RGB->RGBA intermediates (~64-128 MiB per 4096^2 texture) + 3 staging copies + mesh_clone (35.1 MiB) + vessel build (68.2 MiB). The honest peak ceiling is **~1.2 GB** until startup-transient/arena discipline or KTX2 (T4, dependency-gated) lands.
- **<= 400 MB STEADY is reachable today only for Low/Medium sessions** — measured Low steady 377,608 kB (369 MiB), Medium 396,500 kB (387 MiB), both < 400 MB (baseline §6/§7). For High sessions, steady is 871-933 MiB: reachable <= 400 MB only if pixels are fully eliminated AND the ~240-310 MiB baseline floor is addressed.
- **The dominant consumer is arena/baseline retention**, which cache eviction cannot address: measured GAP between steady RSS and sum-of-known-consumers is ~480-650 MiB (High) and ~240-310 MiB (present in EVERY session, including the zero-asset Low session). Even perfect pixel eviction (-384 MiB) leaves ~700 MB steady. Wave 2 proved freed pages are NOT returned to the OS, so eviction's RSS effect is blunted by arena retention.
- The research's ~280-390 MiB steady-floor estimate and ~450-650 MB peak estimate are **ESTIMATES superseded by measurement** (D-02/D-12) — only the measured figures above may be claimed.
- **Unresolved options (NOT adopted):** KTX2 texture compression and f16 pixel storage remain measurement-gated last resorts (D-15 dependency burden + registry verification + visual-regression risk). Cargo.lock unchanged; no dependency landed. Future <= 400 MB work must target the arena/baseline floor or KTX2 — not mesh/pixel cache eviction (Wave-3 lessons §7).

### RAM-03 — safety + physiology + gates + capture parity: **DELIVERED**

| Check | Evidence (this wave, fresh at ac94121) |
|---|---|
| Zero new unsafe/FFI/asm | §2 safety grep: EXACTLY whitelist mobile.rs:19 + lib.rs:63, untouched |
| MODEL.md byte-identical | §3: diff vs phase-start 8fc0475 EMPTY |
| 5.04 L/min + 120/80 mmHg assertions unchanged | §3: assertions intact in simulation/tests/model.rs, tests green; no test weakened |
| fmt/clippy/test green | §1: all three exit 0 at ac94121 (35 passed / 1 ignored) |
| Cargo.lock unchanged | §4: diff vs phase-start EMPTY; zero new deps |
| Capture parity (no visual regression) | Wave 2: dark+light 11 PNGs sha256 IDENTICAL before/after the (later reverted) restructure (pixel-eviction §5); Wave 3: sha256 IDENTICAL across re-runs at byte-identical code (mesh-startup §4c); bench Indices 2,400,000 unchanged in both waves. Wave 4: no code change -> parity preserved by construction. |
| Git local-only | §4: 0 behind / 99 ahead of origin; no pushes; no destructive git ops |

---

## 7. Flags for the orchestrator

1. **ROADMAP path discrepancy — RESOLVED (verified):** criterion 1 now names `.planning/phases/05-runtime-memory-optimization-v1-1/05-METRICS-runtime-baseline.md` (the real dir) — fixed by orchestrator commit e18917b. No action needed; all metrics docs live in the real dir.
2. **RAM-02 verdict for VERIFICATION.md:** the <= 400 MB reduction target is NOT met; the honest-ceiling clause (D-07) is satisfied with measured evidence (§6). VERIFICATION should record RAM-02 as "ceiling documented, target unreachable on current main" — NOT as delivered success.
3. **Clippy freshness caveat:** Wave-4 clippy passed via fingerprint cache (source unchanged since Wave 3's fresh run; code byte-identical, verified). If the orchestrator requires a from-scratch clippy compile, re-run without the cache.

## 8. Final gate line (post-docs-commit re-run, Task 2 verify)

`cargo fmt --all --check` exit 0 | `cargo clippy --locked --workspace --all-targets -- -D warnings` exit 0 | `cargo test --locked --workspace` exit 0 — recorded after the 05-METRICS-phase-gate.md docs commit (docs-only; gates unchanged). See 05-04-SUMMARY.md for the recorded post-commit run.
