# 05-METRICS-mesh-startup.md — Phase 5 Wave 3 (T2 mesh eviction + T3 startup staging): gate verdicts + measured evidence

**Plan:** 05-03 (Wave 3, Runtime Memory Optimization v1.1) · **Requirements:** RAM-02, RAM-03 · **Branch:** main @ 5d361b8 · **Date:** 2026-12-16

> Every figure below is MEASURED at the recorded HEAD (or transcribed from a committed Wave-1/Wave-2 metrics doc at a byte-identical code state). No invented baselines (D-06). The research's optimistic floors are superseded by measurement — measured numbers only.

---

## 0. Code-state validity check (prerequisite for using Wave-1 numbers)

`git diff aefe4ea HEAD -- app/src/exterior.rs app/src/renderer.rs app/src/ui/mod.rs` is **EMPTY** — Wave 2 reverted T1 to the pre-change OnceLock state, so the current code (HEAD 5d361b8) is byte-identical to the state Wave 1 measured (9fdd792-era instrumentation). Therefore Wave 1's `05-METRICS-runtime-baseline.md` figures remain VALID at the current HEAD, and a fresh re-measurement (§4) corroborates them. Gates re-verified green at HEAD: `cargo fmt --all --check` exit 0 · `cargo clippy --locked --workspace --all-targets -- -D warnings` clean · `cargo test --locked --workspace` green (exterior::full_detail_asset, cutaway_assets, retained_bytes_tracks_populated_slots pass; 1 ignored = capture test).

---

## 1. Task 0 gate verdicts (D-12) — written BEFORE any code edit

### T2 gate — mesh-cache eviction/trimming

**Gate condition (plan Task 0):** mesh caches measured as a top steady consumer — retained-bytes ≥ ~40 MiB across visited variants → proceed to Task 1; else document negative result (meshes too small to matter post-T1) and skip.

**Measured evidence (05-METRICS-runtime-baseline.md §3/§8, Wave 1, valid at current HEAD per §0):**

| Mesh slot | Retained bytes | MiB | Source |
|---|---|---|---|
| HEART_FULL mesh | 36,828,160 | 35.1 | baseline §3 (live High-heart a1/a2/a3/e) |
| CUTAWAY_FULL mesh | 38,982,196 | 37.2 | baseline §3 + inline test 030b7d4 |
| CUTAWAY_MEDIUM mesh | 3,635,392 | 3.5 | baseline §3 (b-medium live) |
| OVERVIEW_MESH | 3,635,392 | 3.5 | baseline §3 |
| **Two High variants (heart+cutaway)** | **75,810,356** | **72.3** | sum |
| **All four variants (worst case)** | **~82.9 MB** | **~79.3 MiB** | sum |

**Literal criterion:** mesh retention ≥ ~40 MiB across visited variants → **MET** (72.3 MiB heart+cutaway; ~79 MiB all four).

**Substantive evaluation (the "ACTUAL value" the plan asks for, given the Wave-2 volatility lesson):**
- Mesh ranks **#4** in Wave 1's measured attribution table (§8), BELOW #1 startup-arena retention (~250–600 MiB), #2 HIGH_*_PIXELS (192 MiB/variant), #3 wgpu/eframe baseline floor (~240–310 MiB). It is NOT a "top" steady consumer in substance.
- T1 (pixel eviction) was REJECTED and REVERTED, so the pixel OnceLocks (192 MiB/variant, 384 MiB coexistence) remain. Mesh is **5× smaller** than the dominant pixel consumer.
- Eviction removes only the **INACTIVE** variant's mesh (the active variant must stay): worst-case saving ≈ 35–40 MiB in variant-visiting sessions; **ZERO** single-variant steady benefit (active mesh retained by design) — the SAME structural problem that drove Wave 2's T1 rejection.
- 35–40 MiB is **< 5%** of steady RSS (~893 MiB measured) and **unresolvable** under the host's ±195 MiB RSS volatility (Wave 2 proved the same binary swings 914,756 ↔ 1,114,968 kB). Wave 2 also proved freed pages are NOT returned to the OS (arena retention blunts the RSS effect), so a ~0% RSS delta is expected.
- Research explicitly allows "keep mesh OnceLocks (10× smaller than pixels)" — measurement VALIDATES this option.

**VERDICT: gate criterion literally MET, but the substantive value evaluation says eviction is NOT worth forcing.** Per the plan's Task 1 escape ("If research's 'keep mesh OnceLocks (small)' option wins on measurement, document that verdict instead of forcing eviction"), the **KEEP-AS-IS** verdict is recorded (§2). No mesh-eviction code change. This is a documented negative/marginal-value result, not a silent omission and not a fabricated improvement.

### T3 gate — startup transient ordering/drop discipline

**Gate condition (plan Task 0):** §6 item 4 shows staging/decode-intermediates dominate the peak transient, and §6 item 5 confirms whether GPU-side retention appears in RSS → proceed to Task 2; else document negative result (peak is baseline-dominated, ordering discipline already optimal) and skip.

**Measured evidence (05-METRICS-runtime-baseline.md §4/§5, Wave 1; re-measured at current HEAD §4):**

| Evidence | Figure | Source |
|---|---|---|
| Transient above steady (first High load) | peak 1,241,332 kB − steady 893,240 kB = **348,092 kB ≈ 340 MiB** | current-HEAD re-measurement (§4); Wave 1 a1 = +342.5 MiB |
| Peak VmHWM (High) | **1,241,332 kB ≈ 1.24 GB** | current-HEAD re-measurement (§4); Wave 1 = 1,242,944–1,245,536 kB |
| GPU-side in RSS? | **NO** — device-local VRAM absent from RSS deltas (High−Low = 514,596 kB ≈ CPU-only accounting) | baseline §5 (Pitfall 3 / A1 corroborated) |
| Per-upload isolation | three 64 MiB write_texture calls span ~346 ms; **unresolvable at 250 ms sampling** — staging pooling NOT provable | baseline §4 (A2, MEDIUM confidence) |

**VERDICT: gate MET on transient dominance** (+340 MiB transient above steady; decode/staging/mesh_clone/vessel-build anatomy drives the peak; GPU-side confirmed absent from RSS). Proceed to Task 2 — but the actionable lever (ordering/drop changes) is evaluated against the measured anatomy (§3): the code is ALREADY sequential decode→upload→drop with every transient dropped, and per-upload overlap is unresolvable, so **no ordering/drop change is justified**. Documented as a negative result (ordering discipline already optimal), no code change.

---

## 2. T2 analysis — mesh retention arithmetic + KEEP-AS-IS verdict + Analog 2a verification

### 2a. Analog 2a (REUSE — VERIFY ONLY): mesh_clone is the SOLE transient duplicate

Verified by code reading at current HEAD (no change made):
- `exterior.rs` `load()` returns `(mesh_clone(&cached.0), px)` — `mesh_clone` (exterior.rs:103-108) clones the cached Mesh's two Vecs into an owned `Mesh`.
- `renderer.rs` `Model::new` calls `Geometry::new(d, mesh)` — `Geometry::new` (renderer.rs:37-46) takes `Mesh` **by value** and builds `buffer(d, &m.vertices, …)` / `buffer(d, &m.indices, …)` from slices; the owned `mesh` is **dropped immediately after upload** (end of `Geometry::new` / `Model::new` scope).
- The cached `&'static Mesh` (OnceLock) is the retained copy; `mesh_clone` is the transient duplicate, dropped post-upload. **No second retained copy exists.** ✓ Analog 2a satisfied — nothing to add or remove.

### 2b. KEEP-AS-IS verdict (arithmetic)

Worst-case retained cache if all four variants are visited (current OnceLock design, pixels retained after T1 rejection):
- meshes: 35.1 + 37.2 + 3.5 + 3.5 = **79.3 MiB**
- pixels: 192 (heart) + 192 (cutaway) + 12 (medium) + 12 (overview) = **408 MiB** (High variants dominate)
- If mesh eviction were applied (active-only mesh): meshes drop to ~37 MiB (active cutaway) → saving ≈ **42 MiB**, but pixels (408 MiB) remain untouched.

Actual benefit accounting:
- **Single High session (common case):** active mesh (35.1 MiB) retained in BOTH designs → steady delta = **0 by design**.
- **Variant-visiting session:** saving = inactive variant's mesh ≈ **35–40 MiB** = **~4% of steady RSS** (< 5% gate) and **unresolvable** under ±195 MiB volatility; Wave 2 proved freed pages not returned → expected RSS delta ≈ **0%**.
- **Peak (variant-visiting):** ~35–40 MiB out of 1.24 GB ≈ **3%** (< 5% gate), arena-dominated.

**Verdict: KEEP mesh OnceLocks as-is.** Eviction captures only the inactive variant's ~35–40 MiB — below the ≥5% adoption gate on every resolvable metric, zero single-variant benefit, and the dominant pixel consumer (192 MiB/variant) is untouched (T1 rejected). Research's "keep mesh OnceLocks (10× smaller than pixels)" option is validated by measurement. **No code change; no TDD cycle** (the eviction tests in the plan's behavior block apply only if eviction is implemented).

---

## 3. T3 analysis — transient anatomy + Analog 3a verification + no-justified-change verdict

### 3a. Analog 3a (REUSE — VERIFY ONLY): decode→upload→drop is ALREADY sequential

Verified by code reading at current HEAD:
- `exterior.rs` `load()`: per-variant `get_or_init` populates the pixel OnceLock lazily (D-13 honored — memoization only, NO pre-build, no background thread); `std::array::from_fn(|i| upload_texture(d, q, &pixels[i]))` uploads each texture **sequentially**; `upload_texture` uses `TexelCopyBufferLayout { bytes_per_row: Some(size.width * 4) }` and `TextureUsages::TEXTURE_BINDING | COPY_DST` — **kept intact**.
- `renderer.rs` `Model::new`: `overview: (high && !cutaway).then(|| Geometry::new(d, crate::exterior::overview()))` — overview geometry is **already conditional** (kept).
- Cutaway-medium / overview decode already **lazy** via `get_or_init` (kept).
- Vessel build: `g.vessels[…].get_or_insert_with(...)` in `prepare` — **lazy on first use**, CPU-side `Mesh` freed after `Geometry::new` upload (GPU buffers device-local, absent from RSS per §5).
- Post-model drop: Wave 1 §4 measured RSS drops ~281,760 kB from the peak sample after model build → decode intermediates + staging + mesh_clone + vessel transients are **at least partially freed** (allocator returns some to OS).

**Conclusion:** the sequential decode→upload→drop discipline is already in place; every transient (mesh_clone 35 MiB, vessel 68 MiB) is dropped; nothing is pre-built at startup.

### 3b. Why NO ordering/drop change is justified

- The plan allows "explicit drop of decoded intermediates between the three 64 MiB texture uploads **if measurement shows overlap**". Measurement does NOT show fixable overlap: the three uploads span ~346 ms and are **unresolvable at 250 ms sampling** (baseline §4, A2 MEDIUM confidence). Per-upload staging lifetime is device-managed and NOT directly observable without device-level instrumentation.
- The decoded RgbaImages ARE the retained pixel caches (OnceLock) — they cannot be dropped earlier without touching the pixel cache (T1, rejected/reverted — out of scope).
- wgpu staging pooling: **do NOT assume either way without measurement** (baseline §4 honest limit; A2). No pooling change locked.
- The peak is arena-dominated (baseline §6: ~250–600 MiB arena + ~240–310 MiB baseline floor); ordering discipline cannot measurably reduce it (freed pages not returned — Wave 2 proof).

**Verdict: ordering/drop discipline is ALREADY OPTIMAL. No justified code change.** Transient anatomy documented (§4 peak measurement + baseline §4). Negative result recorded — peak floor ~1.2 GB stands until startup-transient/arena discipline or KTX2 (T4, dependency-gated) lands (D-07 ceiling). **No code change; no capture-gate trigger** (no upload-path change).

---

## 4. Measurements at current HEAD (HEAD 5d361b8)

### 4a. Release-binary startup peak + steady (isolated, PULSE_MEM_BENCH=1 RUST_LOG=debug, 1 Hz /proc sampler, SIGTERM exit 143)

| Run | Startup VmHWM (kB) | Steady VmRSS (kB) | Transient above steady |
|---|---|---|---|
| wave3-current (45 s) | **1,241,332** | 893,240–893,384 | **348,092 kB ≈ 340 MiB** |

Corroborates Wave 1 (peak 1,242,944–1,245,536 kB; steady 892,204–955,148 kB; transient +342.5 MiB). Peak ~1.24 GB, steady ~893 MiB — code state unchanged (§0), baseline holds.

### 4b. Bench parity (asset_decode) — decode_path()/HEART_FULL untouched

`cargo bench --locked --workspace asset_decode` → **Indices: 2400000** (unchanged); bench Peak RSS (VmHWM) **104,336 kB** (Wave 2 recorded 104,340 kB — identical). `decode_path()`/`heart_full()`/`HEART_FULL` byte-identical (exterior.rs unchanged, §0). Pitfall 4 parity proven.

### 4c. Capture parity + PNG sha256 (both themes, sequential, SMALL=1 PULSE_CPU=1)

No renderer/geometry code changed (§0: renderer.rs/exterior.rs diff empty) → capture parity preserved **by construction**. Confirmed by running the capture at current HEAD:
- **Dark:** 11 PNGs (thorax/heart/micro/body/pulmonary/exterior/medium/low/settings/section-low/section-medium) → `/tmp/opencode/pixel-parity-05-03/before-dark.sha256`.
- **Light (PULSE_THEME=light):** 11 `*-light.png` → `before-light.sha256`.
- **Determinism:** dark re-run sha256 **IDENTICAL** across re-run (capture deterministic at current HEAD).
- Since there is no code change, before = after trivially (no "after" capture needed — nothing changed). PNG visual integrity PRESERVED.

### 4d. Invariant checks (all green)

- `cargo fmt --all --check` exit 0 · `cargo clippy --locked --workspace --all-targets -- -D warnings` clean · `cargo test --locked --workspace` green.
- Safety grep: unsafe/FFI/asm ONLY at whitelist `app/src/ui/mobile.rs:19` + `app/src/lib.rs:63` (untouched). Zero new unsafe/FFI/asm.
- `git diff HEAD -- MODEL.md simulation/tests/model.rs` EMPTY (byte-identical). 5.04 L/min + 120/80 mmHg assertions intact (tests green).
- `git diff HEAD -- Cargo.lock` EMPTY — zero new deps, lockfile unchanged.
- decode_path()/HEART_FULL byte-identical; bench Indices: 2400000 unchanged.

---

## 5. Environment metadata (D-03 / D-06 / Pitfall 8)

| Item | Value |
|---|---|
| Measured HEAD | 5d361b8 (code byte-identical to Wave-1 measured state per §0) |
| rustc / cargo | 1.99.1 (58cf8f9c3 2026-10-13) / 1.99.1 (5f94df478 2026-08-27) |
| Global rustflags | `-C target-cpu=native -C code-model=small` (~/.cargo/config.toml) — recorded, NOT altered (Pitfall 8) |
| GPU / driver | NVIDIA GeForce RTX 3060, driver 620.85.02, Vulkan backend (capture adapter log confirms) |
| Compositor | Hyprland live — release binary launched windowed (D-03); app launches fine |
| CUDA-engine contamination | Strata CUDA inference engine resident (~18 GB RSS) during runs; recorded per D-03. Does NOT enter target process's own VmRSS/VmHWM. |
| Realism preference | ~/.config/pulse-atlas/realism = **High** (pinned; Pitfall 9) |
| Run discipline | SEQUENTIAL + ISOLATED (Pitfall 5); SIGTERM exit 143 (clean); 1 Hz /proc sampler |

---

## 6. Adoption verdicts (D-12-style, Phase 2 wave-1 / Phase 5 wave-2 precedent)

**Gate rule:** ADOPT only if measured improvement ≥ 5% AND consistent (or deterministic retained_bytes proof where RSS is unresolvable — state which instrument proves it); otherwise REVERT/skip + document negative result.

| Change | Measured result | Instrument | Verdict |
|---|---|---|---|
| **T2 mesh eviction** | NOT implemented. Worst-case saving ≈ 35–40 MiB (inactive mesh only), < 5% of steady, RSS-unresolvable (±195 MiB volatility), zero single-variant benefit, freed pages not returned (Wave 2 proof) | retained_bytes (deterministic) shows only ~42 MiB worst-case mesh reduction — below gate | **KEEP-AS-IS (no change)** — negative/marginal-value result documented |
| **T3 ordering/drop** | NOT implemented. Ordering already optimal (Analog 3a verified); per-upload overlap unresolvable at 250 ms; no measured overlap to fix; peak arena-dominated | peak VmHWM measured (1,241,332 kB) = baseline; no delta possible without a change | **NO JUSTIFIED CHANGE (no change)** — transient anatomy documented; ordering discipline already optimal |

**No code changes → no adoption/revert commits for code.** Both waves resolve to documented negative/marginal results. RAM-02/RAM-03 remain OPEN (not delivered by cache eviction; arena + baseline floor dominate — Wave 1 §6/§7 ceiling).

**Honest ceiling restated (D-07):** ≤ 400 MB peak is NOT reachable on current main (measured 1.24 GB); the honest peak ceiling is ~1.2 GB until startup-transient/arena discipline or KTX2 (T4, dependency-gated) lands. Mesh/pixel eviction cannot reach it (pixels 192 MiB/variant + arena ~250–600 MiB + baseline ~240–310 MiB untouched).

---

## 7. Lessons carried forward

- The mesh signal (40–80 MiB) is the SAME unresolvable-by-RSS class Wave 2 flagged; retained_bytes can prove cache reductions but a ~40 MiB worst-case reduction below the 5% gate does not justify a restructure + re-decode hitch.
- "Do not force it": when a gate's literal criterion is met but the substantive value is marginal AND below the adoption threshold, document the negative result rather than implementing a change that cannot meet the gate.
- Future ≤400 MB work must target the arena/baseline floor (~240–650 MiB) or KTX2 (T4), not mesh/pixel cache eviction.