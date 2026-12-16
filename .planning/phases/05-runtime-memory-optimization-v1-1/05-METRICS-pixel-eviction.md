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

_(to be filled in Task 2: dark + light capture runs at aefe4ea, PNG sha256 baseline)_

---

## 3. Release-binary before/after RSS (steady + startup peak)

_(to be filled in Task 2)_

---

## 4. Variant-visiting eviction proof (coexistence check → active-only)

_(to be filled in Task 2)_

---

## 5. Capture parity + PNG sha256 comparison (Pitfall 1: gate is particle-only)

_(to be filled in Task 2)_

---

## 6. Adoption gate verdict (D-12-style, Phase 2 wave-1 precedent)

_(to be filled in Task 2: ADOPT only if measured steady improvement ≥ 5% AND consistent across repeated runs; else REVERT + document negative result)_
