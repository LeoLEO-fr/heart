# 05-METRICS-pixel-eviction.md — Phase 5 T1 pixel-eviction: before/after measurement + adoption gate

**Plan:** 05-02 (Wave 2, Runtime Memory Optimization v1.1) · **Requirements:** RAM-02, RAM-03 · **Lever:** T1 — evictable active-variant pixel cache (replace the four never-evictable `OnceLock<[RgbaImage; 3]>` pixel statics, exterior.rs:98-101)

> Every number below is MEASURED at the recorded HEAD with the recorded environment (D-06). No invented baselines. The research's optimistic −192/−384 MiB floor is a CACHE-SIZE reduction, NOT an RSS reduction — arena/baseline retention blunts it; the ACTUAL RSS delta is measured in §3-§5, never transcribed from research.

---

## 0. Task 0 gate verdict (D-12) — written BEFORE any code edit

**Gate condition (plan Task 0):** confirm pixel caches are the top steady-state consumer — retained-bytes shows ≥ ~192 MiB pixel retention at steady High, OR the coexistence check shows both High variants' 384 MiB coexisting. CONDITION MET → proceed to Task 1; NOT MET → skip code, document negative result.

**Measured evidence (05-METRICS-runtime-baseline.md, Wave 1, HEAD 9fdd792 + 030b7d4):**

| Evidence | Figure | Source |
|---|---|---|
| Pixel retention at steady High | retained_bytes = 238,154,752 B = 35.1 MiB mesh + **192 MiB pixels** (HIGH_HEART_PIXELS) | baseline §3, live High-heart sessions a1/a2/a3/e |
| Both High variants coexist | worst-case retained **478,463,540 B = 456.3 MiB** (384 MiB pixels + ~72 MiB meshes); OnceLock never evicts | baseline §3 + inline test 030b7d4 (cutaway pixel slot 201,326,592 B = 3×4096²×4 asserted) |
| Attribution rank | HIGH_*_PIXELS = **#2** steady consumer; **#1** is startup-transient arena retention (~250–600 MiB) which cache eviction CANNOT address; pixels are the largest LIVE-retained EVICTABLE consumer | baseline §8 |

**VERDICT: MET → proceed to Task 1.** Both disjuncts hold (≥192 MiB pixel retention at steady High AND 384 MiB coexistence proven). T1 targets the top EVICTABLE lever. Honest scope note (D-06/D-07): the −384 MiB (visiting) / −192 MiB figures are CACHE-SIZE reductions; the dominant #1/#3 consumers (arena + baseline floor ~240–650 MiB) are untouched by cache eviction, so the ACTUAL steady RSS delta must be measured, not assumed (§3–§5 below). The gate threshold is satisfiable per Wave 1's answered coexistence check.

---

## 1. Environment metadata (D-03 / D-06 / Pitfall 8)

| Item | Value |
|---|---|
| Pre-change HEAD | aefe4ea (docs(state) wave-1 complete; code at 9fdd792-era instrumentation + 030b7d4 test) |
| rustc / cargo | 1.99.1 (58cf8f9c3 2026-10-13) / 1.99.1 (5f94df478 2026-08-27) |
| Global rustflags | `-C target-cpu=native -C code-model=small` (~/.cargo/config.toml) — recorded, NOT altered (Pitfall 8); before/after pairs share these flags |
| GPU / driver | NVIDIA GeForce RTX 3060, driver 620.85.02, Vulkan backend |
| Compositor | Hyprland live — release binary launched windowed (D-03) |
| CUDA-engine contamination | Strata CUDA inference engine resident (~18 GB RSS) during runs; recorded per D-03. Does NOT enter the target process's own VmRSS/VmHWM. |
| Realism preference | ~/.config/pulse-atlas/realism = **High** (pinned; Pitfall 9) |
| Run discipline | SEQUENTIAL + ISOLATED (Pitfall 5); adjacent in-session before/after pairs (D-06) |
| Bench parity constant (PRE) | `cargo bench --locked --workspace asset_decode` → **Indices: 2400000**, Peak RSS (VmHWM) 104,340 kB — measured at aefe4ea BEFORE the restructure |

---

## 2. Baseline PNG capture (F2 step 1 — BEFORE any eviction code)

Captured at aefe4ea (pre-change), SMALL=1 PULSE_CPU=1, sequential, both themes:

- **Dark:** 11 PNGs under target/ (body/exterior/heart/low/medium/micro/pulmonary/section-low/section-medium/settings/thorax). sha256 recorded to `/tmp/opencode/pixel-parity-05-02/before-dark.sha256`. Re-ran once → sha256 IDENTICAL across re-run (capture is deterministic).
- **Light (PULSE_THEME=light):** 11 `*-light.png`. sha256 recorded to `before-light.sha256`.
- Capture-process RSS sampling (variant-visiting session): max VmHWM **1,283,580 kB**, max RSS **1,233,120 kB** (first run; sampler missed the process during the debug-compile window — re-run sampled 37 points).

---

## 3. Release-binary before/after RSS (steady + startup peak) — High-heart single variant

PULSE_MEM_BENCH=1 RUST_LOG=debug, ~45 s sessions, SIGTERM (exit 143), sequential + isolated:

| Run | Time | Startup VmHWM (kB) | Steady VmRSS (kB) | retained_bytes |
|---|---|---|---|---|
| BEFORE b1 | 06:38 | 1,244,048 | 914,756 | 238,154,752 |
| BEFORE b2 | 06:39 | 1,244,164 | 914,716–914,788 | 238,154,752 |
| AFTER a1 | 06:52 | 1,448,552 | 1,159,284 | 238,154,752 |
| AFTER a2 | 06:53 | 1,459,492 | 1,143,480–1,143,484 | 238,154,752 |
| AFTER a3 | 06:54 | 1,459,396 | 1,136,284 | 238,154,752 |

**Initial (cross-time) read:** AFTER steady ~1.14 GB vs BEFORE ~0.91 GB — appeared to be a ~225 MiB INCREASE. This triggered a rigorous same-window A/B control (§3b) to rule out environmental drift.

### 3b. Same-window A/B control (decisive)

Rebuilt the OLD (aefe4ea) binary and the NEW (3be96d8) binary back-to-back in the SAME time window (~09:57/09:58), identical rustflags:

| Binary | Steady VmRSS (kB) | Startup VmHWM (kB) | retained_bytes |
|---|---|---|---|
| OLD (aefe4ea, OnceLock) | 1,114,968 | 1,458,512 | 238,154,752 |
| NEW (3be96d8, evictable) | 1,131,204 | 1,458,552 | 238,154,752 |

**Same-window delta: +16,236 kB (~+1.4%)** — statistically indistinguishable (within noise). The earlier "increase" was **environmental drift**, NOT the restructure.

**Environmental volatility proof:** the SAME aefe4ea binary measured steady 914,756 kB at 06:38 but 1,114,968 kB at 09:57 — a **200,212 kB (~195 MiB)** swing for identical code. This volatility is comparable to the 192 MiB pixel signal, so RSS **cannot resolve** the eviction effect in this environment.

**Single-variant interpretation (by design):** the active variant's pixels remain retained in BOTH designs, so single-variant steady RSS delta ≈ 0. T1's benefit is only in variant-visiting sessions (§4).

---

## 4. Variant-visiting eviction proof (coexistence check → active-only)

The capture process visits High-heart (idx0) → High-cutaway (idx1) → Medium → Low in ONE process — the variant-visiting session T1 targets. Same-window A/B (OLD aefe4ea then NEW 3be96d8, back-to-back):

| Session | Max RSS (kB) | Max VmHWM (kB) |
|---|---|---|
| OLD-VISIT (OnceLock coexistence) | 1,363,440 | 1,392,680 |
| NEW-VISIT (evictable) | 1,383,064 | 1,383,064 |

**Peak (binding constraint): NO reduction** — NEW peak is ~equal/slightly higher (+19,624 kB RSS, −9,616 kB VmHWM, both within sampling noise). The trajectories show the peak is dominated by startup/particle-arena transients (~1.07→1.38 GB spikes present in BOTH), and the freed-pixel pages are NOT returned to the OS (arena/allocator retention blunts the RSS effect). The expected ~192 MiB variant-visiting reduction is **not visible in RSS** — buried under ±195 MiB environmental volatility and arena transients.

**Retained-bytes (deterministic instrument) — the real proof:** the inline unit test `pixel_retention_is_active_variant_only` (GREEN, commit 3be96d8) proves the evictable table retains ONLY the active variant's 192 MiB (3×4096²×4) after a key switch, NOT the 384 MiB coexistence — and `retained_bytes(Option<&PixelCache>)` reflects active-only. So the CACHE reduction (192 MiB) is real and proven; the RSS reduction is not measurable here.

---

## 5. Capture parity + PNG sha256 comparison (Pitfall 1: gate is particle-only)

Recaptured AFTER the restructure (3be96d8), sequential, both themes, and compared directly by sha256 against the §2 baseline:

- **Dark:** 11 PNGs — `diff before-dark-only.sha256 after-dark-only.sha256` → **IDENTICAL** (byte-identical after restructure).
- **Light:** 11 `*-light.png` — `diff before-light.sha256 after-light.sha256` → **IDENTICAL** (byte-identical after restructure).
- **Bench parity:** `cargo bench --locked --workspace asset_decode` re-run → **Indices: 2400000** unchanged (decode_path()/heart_full()/HEART_FULL untouched; Pitfall 4 parity proven).

PNG visual integrity: PRESERVED (no regression). The pixel-identical restructure left both themes byte-identical.

---

## 6. Adoption gate verdict (D-12-style, Phase 2 wave-1 precedent)

**Gate rule:** ADOPT only if measured steady RSS improvement ≥ 5% AND consistent across repeated runs; otherwise REVERT + document negative result.

**Measured evidence:**

| Check | Result | Gate |
|---|---|---|
| Single-variant steady improvement (same-window A/B) | +1.4% (noise) — ≈ 0% by design | FAIL (< 5%) |
| Variant-visiting peak (binding constraint) | no reduction (~0%, arena-dominated) | FAIL (< 5%) |
| Consistency across repeated runs | NOT consistent — environmental volatility ±195 MiB swamps the 192 MiB signal | FAIL |
| PNG sha256 (both themes) | IDENTICAL | PASS |
| Bench parity Indices: 2400000 | unchanged | PASS |
| Green-commit gate compliance | **FAILED** — 3be96d8 carried `clippy::too_many_arguments` (Model::new → 8 args) + fmt import-order violation; committed without re-running clippy/fmt after the signature change | FAIL (regression) |

**VERDICT: REJECT → REVERTED (commit f5d85bf).** Negative result documented (D-07: no false success claim).

**Why rejected:**
1. **RSS adoption gate not met.** The evictable pixel cache reduces RETAINED cache bytes by 192 MiB (proven by unit test + `retained_bytes`), but the measured RSS does NOT improve ≥ 5%: single-variant ≈ 0% (active pixels retained by design), variant-visiting peak unchanged (arena transients dominate; freed pages not returned). The 192 MiB signal is buried under ±195 MiB environmental RSS volatility (same binary, two times: 914,756 vs 1,114,968 kB).
2. **Gate violations in the GREEN commit.** 3be96d8 introduced `clippy::too_many_arguments` on `Model::new` (8 args) and a fmt import-order violation — committed without re-running the fmt/clippy gates after the signature change. This is a regression against the "gates green at every commit" requirement.
3. **Goal unreachable by T1 alone.** Steady RSS remains ~1.1 GB in both designs — far above the ≤ 400 MB goal. The dominant consumers (startup arena ~250–600 MiB + baseline floor ~240–650 MiB) are untouched by pixel-cache eviction; even perfect eviction (−384 MiB) leaves ~700 MB. T1 is necessary-but-insufficient for RAM-02's goal.

**Revert action:** restored app/src/exterior.rs, app/src/renderer.rs, app/src/ui/mod.rs to the pre-change aefe4ea state (commit f5d85bf). Gates re-verified green on the restored state (fmt=0, clippy=0, all tests pass incl. the original `retained_bytes_tracks_populated_slots`). The never-evictable OnceLock coexistence design is RETAINED for now; pixel/mesh eviction remains an open lever for a future wave with a measurement method that can resolve the signal (or a goal re-scoped to the arena/baseline floor, which T1 cannot address).

**Lessons for future waves:**
- RSS in this environment has ±195 MiB volatility — a 192 MiB cache signal is unresolvable by wall-clock RSS alone. Use the deterministic `retained_bytes` instrument (or allocator-level introspection) to prove cache reductions, and treat RSS as corroborating only when volatility < signal.
- Always re-run fmt + clippy after ANY signature change (cargo test does NOT trigger clippy lints). The GREEN commit's gate violation was caught only by the post-hoc A/B control.
