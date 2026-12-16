# 05-METRICS-runtime-baseline.md — Phase 5 Runtime RSS baseline (main HEAD)

**Plan:** 05-01 (Wave 1) · **Requirements:** RAM-01, RAM-03 · **Method:** D-03 (release binary under live Hyprland, /proc VmRSS+VmHWM sampling, sequential + isolated runs) · **Baseline validity:** D-02 (measured on main, NOT the experiment-branch cb15ce4 figures)

> Every number below was measured at the recorded HEAD with the recorded environment. No invented baselines (D-06). The experiment-branch 944 MB / 1.29 GB figures are NOT used as a baseline anywhere; they appear only as the invalid comparison D-02 forbids.

---

## 0. Environment metadata (D-03 / D-06 / Pitfall 8)

| Item | Value |
|---|---|
| Measured HEAD | 9fdd792 (feat commit carrying the instrumentation). Test commit 030b7d4 adds #[test] code only — zero runtime impact. Plan anchors verified at c6e1d7d-era; commits c6e1d7d..e18917b are docs-only. |
| rustc / cargo | 1.99.1 (58cf8f9c3 2026-10-13) / 1.99.1 (5f94df478 2026-08-27) |
| GPU / driver | NVIDIA GeForce RTX 3060, driver 620.85.02, Vulkan backend (adapter log driver_info "620.85.02", DiscreteGpu) |
| Global rustflags | -C target-cpu=native -C code-model=small (from ~/.cargo/config.toml) — **recorded, NOT altered** (D-06, Pitfall 8). Later-wave before/after pairs must share these flags. |
| Compositor | Hyprland live (wayland-1, PID 1283) — release binary launched windowed per D-03 (window appears on screen; expected) |
| **CUDA-engine contamination** | Resident strata CUDA inference engine (PID 408460, **~18.4 GB RSS**) present during every run; also opencode-cli (~897 MB) and librewolf (~830 MB) resident. Recorded per D-03. These contaminate the system-wide memory window but do NOT enter the target process's own per-process VmRSS/VmHWM. |
| Realism preference | ~/.config/pulse-atlas/realism = **High** (default per realism.rs:23-33 on 12 threads, Pitfall 9). Medium/Low pinned per session, restored to High afterward. |
| Run discipline | SEQUENTIAL + ISOLATED (Pitfall 5): one process at a time, no concurrent heavy work; each run SIGTERM-clean (exit 143, verified); in-process 250 ms sampler (PULSE_MEM_BENCH=1) + external 1 Hz /proc loop correlated by timestamp. |
| Sampler | env-gated PULSE_MEM_BENCH (off-by-default proven: default run logs 0 sampler lines); parses VmRSS+VmHWM (VmRSS per-stage per Pitfall 2); never touches Gpu/wgpu (Pitfall 3). |

---

## 1. §6 item 1 — Startup VmHWM + steady VmRSS on main (D-02 re-measure)

Four High-heart release sessions (a1, a2, a3, e), 35–62 s each, sequential/isolated:

| Run | Startup VmHWM (kB) | Steady VmRSS (kB) | Steady (MiB) |
|---|---|---|---|
| a1 | 1,242,944 | 892,204 | 871.3 |
| a2 | 1,243,916 | 914,128 | 892.7 |
| a3 | 1,245,536 | 914,604 | 893.2 |
| e  | 1,244,248 | 955,148 | 932.8 |

- **Startup VmHWM: 1,242,944–1,245,536 kB (1.186–1.188 GiB ≈ 1.273–1.275 GB decimal).** Consistent across runs (spread 2,592 kB ≈ 0.2%).
- **Steady VmRSS: 892,204–955,148 kB (871–933 MiB).** Run-to-run spread ~63 MB (≈7%) — allocator-arena variance; within any single run the steady figure is rock-stable (a1 steady-window min = max = 892,204 kB).
- These are MAIN-head figures, NOT the experiment-branch cb15ce4 944 MB / 1.29 GB (D-02 honored).
---

## 2. §6 item 2 — Per-stage breakdown (session a1, in-process 250 ms sampler + tracing markers)

Stage markers (tracing, timestamped) correlated with the 250 ms in-process sampler and the external 1 Hz loop:

| Stage | Marker (UTC) | RSS at stage (kB) | Δ vs prior stage |
|---|---|---|---|
| process start | 05:55:40.317 "Pulse Atlas starting" | 6,132 | — |
| wgpu instance/adapter | ~05:55:41.3 (adapter log) | 61,856 | +55,724 kB (60.4→54.4 MiB rise) |
| atlas build + blood | 05:55:41.549 "built procedural anatomy" parts=3999; 05:55:41.554 "built blood storage" storage_bytes=4,426,712 seeds=13345 | 365,752 (sample 41.567) | **+303,896 kB (296.8 MiB)** |
| Gpu::new (WGSL shader compile + eager meshes + buffers + pipelines) | 05:55:41.607 "gpu resources ready" | 680,400 (sample 41.817) | **+314,648 kB (307.3 MiB)** |
| exterior asset decode + GPU upload + model build | 05:55:41.956 "exterior assets loaded" retained_bytes=238,154,752; 05:55:41.966 "anatomy model built" | 1,173,964 (sample 42.067); **VmHWM 1,242,944** | **+493,564 kB (482.0 MiB); peak +562,544 kB over prior** |
| vessel geometry build (High detail) | 05:55:42.067 "vessel geometry built" vertices=831,030 indices=4,590,894 | (inside peak window) | transient 71,549,496 B = 68.2 MiB (verts 53,185,920 + indices 18,363,576) |
| post-model drop | 05:55:42.317 | 913,972 | −260,0 MB freed (transients partially returned) |
| UI steady | 05:55:42.3+ (stable) | **892,204** | rock-stable thereafter |

Notes:
- The "ui steady" marker fires at 05:55:41.610 (first update() frame, BEFORE the lazy Model::new build) with retained_bytes=0; the retained attribution lives on the "anatomy model built" marker (05:55:41.966). The steady RSS figure comes from the sampler after the model drop.
- The atlas-build stage jump (+296.8 MiB) far exceeds the known retained procedural-atlas data (~10–20 MiB estimate for 3999 parts) → most of it is build intermediates retained in allocator arenas (see §6 item 6).
- Shader compile is NOT a major consumer in isolation: the Gpu::new stage (+307.3 MiB) bundles shader compile + eager procedural meshes + buffers + pipelines; WGSL sources total only 12,624 B (research §2.1). The stage is dominated by buffer/mesh creation + arena retention, not WGSL bytes.

---

## 3. §6 item 3 — Variant coexistence (which caches populate per realism/section)

Measured retained_bytes() per session (deterministic cache introspection, exterior.rs):

| Session | realism / section | retained_bytes (B) | Slots populated |
|---|---|---|---|
| a1/a2/a3/e (live) | High / heart (mode 0) | **238,154,752** | HEART_FULL mesh 36,828,160 + HIGH_HEART_PIXELS 201,326,592 (192 MiB) |
| b-medium (live, pref pinned) | Medium / heart | **16,218,304** | OVERVIEW_MESH 3,635,392 + OVERVIEW_PIXELS 12,582,912 (12 MiB) |
| c-low (live, pref pinned) | Low / heart | **0** | none (procedural Mesh::heart + blank 1×1 textures; no pixel/mesh cache) |
| inline test 030b7d4 | High / section (cutaway) | measured slot sizes | CUTAWAY_FULL mesh **38,982,196** + HIGH_CUTAWAY_PIXELS **201,326,592** (asserted = 3×4096²×4) |

**Coexistence verdict — YES, both High variants coexist in a variant-visiting session.** OnceLock pixel/mesh caches are never evicted (exterior.rs:94-101; no eviction path exists in the code); load() populates each variant's slot via get_or_init on first use, so visiting Heart section (mode 1, High) ADDS the cutaway slots without freeing the heart slots. Worst-case retention if all four High-relevant slots populate:

36,828,160 + 201,326,592 + 38,982,196 + 201,326,592 = **478,463,540 B = 456.3 MiB**

**F4 gate naming (which session/measurement proves coexistence):**
- The **single-variant 192 MiB** pixel figure is proven by the **live High-heart sessions** (a1/a2/a3/e): retained_bytes = 238,154,752 B = 35.1 MiB mesh + 192 MiB pixels (HIGH_HEART_PIXELS).
- The **−384 MiB coexistence** figure is proven by: (1) the same live High-heart sessions (192 MiB heart pixels), (2) the **inline retained_bytes test (commit 030b7d4)** measuring the cutaway mesh slot (38,982,196 B) and cutaway pixel slot (201,326,592 B = 192 MiB), and (3) the **structural OnceLock non-eviction** fact (load() get_or_init adds, never replaces). Together: both High pixel sets (2 × 192 MiB = 384 MiB) coexist once both variants are visited.
- Therefore T1 (active-variant pixel eviction) is worth **−384 MiB in variant-visiting sessions, −192 MiB in single-variant sessions**.

**Honest limitation:** the live release binary cannot switch to Heart section without a UI click, and the window is native-Wayland (winit bound wl_output globals) — xdotool (XWayland) and hyprctl (no input-injection subcommand) cannot drive it with the tools available this session. The cutaway slot sizes were therefore measured **deterministically via the inline retained_bytes test** (same arithmetic the live marker uses) rather than via a live cutaway session. The heart/medium/low figures are live-process measurements.
---

## 4. §6 item 4 — First-High-load transient anatomy (PEAK floor, §4 of research)

Observed RSS curve through the first High load (session a1, 250 ms resolution):

- 680,400 kB (post-Gpu::new) → **1,173,964 kB** (mid exterior decode/upload, sample 42.067) → **VmHWM 1,242,944 kB** (peak) → 913,972 kB (post-model drop) → 892,204 kB (steady).
- **Transient magnitude above steady = 1,242,944 − 892,204 = 350,740 kB ≈ 342.5 MiB** (a1). Peak sits ~562,544 kB above the pre-asset stage.
- After the model build completes, RSS drops ~281,760 kB from the peak sample → decode intermediates + staging copies + mesh_clone + vessel-build transients are at least PARTIALLY freed (allocator returns some to the OS). Steady does NOT return to the pre-asset level — ~227 MiB of retained pixels+mesh plus arena retention remain.

**Per-upload isolation (honest limit):** the three 64 MiB write_texture calls span the whole exterior-load window (05:55:41.610 → 05:55:41.956 ≈ 346 ms). At 250 ms sampling the uploads cannot be individually resolved; whether wgpu frees/pools staging BETWEEN the three calls is NOT directly observable without device-level instrumentation (research A2, MEDIUM confidence). The observed monotonic rise-then-drop is CONSISTENT with the sequential decode→upload→drop code shape (exterior.rs:239 array::from_fn; renderer.rs:37-46 Geometry::new consumes the clone) but does not PROVE staging pooling. Do not lock a wgpu-pooling assumption from this (VALIDATION manual-verify note).

**Decode-intermediate magnitude:** bounded by the transient peak (+342.5 MiB above steady), which stacks: image-crate RGB→RGBA intermediates (~64–128 MiB per 4096² texture, research A6 estimate) + 3 staging copies + mesh_clone (35.1 MiB) + vessel build (68.2 MiB, High detail). The peak floor therefore cannot reach 400 MB while any 4096² decode occurs (D-07 ceiling — see §7).

---

## 5. §6 item 5 — CPU-vs-GPU split confirmation (Pitfall 3 / A1)

Cross-session deltas isolate the CPU-side burden:

| Comparison | Δ steady VmRSS | Explanation |
|---|---|---|
| Medium − Low | 396,500 − 377,608 = **18,892 kB** | ≈ Medium retained (15.5 MiB) + overview GLB rodata (~1.8 MB). Variant delta ≈ CPU retained bytes. |
| High − Low | 892,204 − 377,608 = **514,596 kB** | ≈ High retained (227.1 MiB) + heart GLB rodata (27.2 MB) + vessel-High transient (68.2 MiB, arena) + decode/staging intermediates (arena). |

**Confirmation:** GPU-side textures (3 × 64 MiB) and vessel buffers do NOT appear as extra RSS. If device-local VRAM were counted host-visible, High steady would exceed the CPU-only accounting by ≥192 MiB (the texture set) on top of the retained CPU pixels. The measured deltas are consistent with CPU-only retention + transient arena, i.e. **Vulkan device-local memory is NOT in process RSS** (Pitfall 3; research A1 now corroborated by measurement). The technique ranking is unchanged.

**Caveat:** staging-buffer retention cannot be fully disentangled from arena retention without device instrumentation; the split above attributes the residual to transient arena, which is the conservative reading.

---

## 6. §6 item 6 — Allocator headroom (steady VmRSS vs sum-of-known-consumers)

Steady (High-heart, 892 MiB) vs known CPU consumers:

| Consumer | Size | Basis |
|---|---|---|
| exterior retained (pixels+mesh) | 227.1 MiB | measured retained_bytes 238,154,752 |
| blood + seeds + guides | ~5.0 MiB | measured storage_bytes 4,426,712 + 13,345×48 + 3,999×48 |
| procedural atlas (retained Arc) | ~10–20 MiB | ESTIMATE (3999 parts; no introspection helper) |
| touched rodata (heart GLB 27.2 MB + code pages) | ~30–60 MiB | ESTIMATE |
| wgpu/eframe CPU overhead | ~10–80 MiB | ESTIMATE (A5, unmeasured) |
| **Known sum** | **~282–392 MiB** | |
| **Measured steady** | **871–933 MiB** | |
| **GAP (headroom)** | **~480–650 MiB** | allocator-arena retention + unmeasured overhead |

**Decisive sub-finding — the baseline floor:** even the LOW session (ZERO exterior assets, retained_bytes=0) sits at **377,608 kB = 369 MiB steady**, versus ~60–130 MiB of known consumers → a **~240–310 MiB baseline gap present in every session**. Source: startup-transient arena retention (atlas-build stage jump +296.8 MiB, Gpu::new stage jump +307.3 MiB — freed intermediates held in glibc arenas) + unmeasured wgpu/eframe baseline.

**Implication for waves 2–3 (D-12):** cache eviction alone does NOT reach ≤400 MB. Removing 192 MiB of live pixel retention from the High-heart session leaves ~700 MiB steady (arena + baseline dominate). Eviction's ACTUAL RSS reduction must be measured per wave (before/after), and the ≤400 MB target likely requires addressing the baseline floor / allocator behavior, which the research inventory (§2.3) underestimated. The measured breakdown re-ranks the leads (attribution table §8).

---

## 7. D-07 floor sanity-check (~280–390 MiB research estimate vs measured)

Research §4 steady-floor estimate (post-eviction, single High variant): ~280–390 MiB. Measured reality:

- Single High variant (no eviction): **871–933 MiB** steady — ~500 MiB ABOVE the research floor, because the research floor summed only known consumers and omitted arena/baseline retention.
- Low baseline: **369 MiB**; Medium: **387 MiB** (both < 400 MB).
- Peak (High): **1.24 GB** — the binding ≤400 MB constraint is unreachable on current main while any 4096² decode occurs.

**Honest ceiling (D-07):** ≤400 MB STEADY is reachable today only for Low/Medium-like sessions (369–387 MiB measured) or a High session with pixels fully eliminated AND the ~240–310 MiB baseline floor addressed. ≤400 MB PEAK is NOT reachable on current main (measured 1.24 GB); the honest peak ceiling is ~1.2 GB until startup-transient/arena discipline or KTX2 (T4, dependency-gated) lands. Do NOT claim 400 MB success; document the ceiling with these measured figures. The research floor estimate is OPTIMISTIC — measurement supersedes it (D-02/D-12).
---

## 8. Top-consumer attribution table (RESEARCH §2.3 re-validated against measured numbers)

Ranked by MEASURED steady-state contribution (High-heart session, 871–933 MiB). This re-validates — and partially re-ranks — the research §2.3 inventory (D-12: leads → measured consumers):

| # | Consumer | Measured evidence | Steady retention | vs research §2.3 rank |
|---|---|---|---|---|
| 1 | **Startup-transient arena retention** (atlas-build +296.8 MiB stage jump, Gpu::new +307.3 MiB, decode/staging/vessel transients) | stage-jump curve (§2); Low-session baseline gap ~240–310 MiB (§6) | **~250–600 MiB (dominant; retained-vs-freed split unmeasured)** | research did NOT rank this — it assumed known consumers dominate; measurement shows arena/baseline is the largest steady share |
| 2 | **HIGH_*_PIXELS RgbaImage caches** (192 MiB per visited High variant; 384 MiB if both) | live retained_bytes 238,154,752 (§3); cutaway slot measured 030b7d4 | **192 MiB/variant; 384 MiB worst case** | research #1 — confirmed as largest LIVE-retained consumer, but #2 overall after arena |
| 3 | **wgpu/eframe baseline floor** | Low steady 369 MiB − known ~60–130 MiB (§6) | **~240–310 MiB (ESTIMATE, unmeasured split)** | research #6 (10–50 MiB) — measurement shows the baseline floor is far larger |
| 4 | **Mesh OnceLock caches** (4 variants) | heart 36,828,160 + cutaway 38,982,196 measured (§3) | ~35–39 MiB/variant; ~80 MiB all four | research #2 — confirmed |
| 5 | **Touched rodata assets** (GLB/JPEG pages) | heart GLB 27.2 MB file measured | ~30–60 MiB | research #4 — confirmed |
| 6 | **Blood + atlas data + guides** | storage_bytes 4,426,712 measured; atlas ~10–20 MiB est | ~5 MiB + ~15 MiB | research #5 — confirmed |
| 7 | **GPU-side** (textures, buffers, MSAA, atlas) | absent from RSS deltas (§5) | **0 RSS — device-local VRAM** | research #7 — confirmed (A1 corroborated) |

**Wave-2/3 targeting consequence (D-12):** pixel eviction (T1) targets #2 and removes up to 384 MiB of LIVE retention, but #1/#3 (arena + baseline) dominate steady RSS and are NOT addressed by cache eviction. Any T1/T2 before/after must measure the ACTUAL RSS delta (arena retention may blunt the reduction). The ≤400 MB goal additionally requires baseline-floor work the research flagged only as an estimate.

---

## 9. Flags for the orchestrator

1. **ROADMAP path discrepancy (F1):** ROADMAP success criterion 1 names `.planning/phases/05-runtime-memory-optimization/05-METRICS-runtime-baseline.md`, but the real phase dir is `05-runtime-memory-optimization-v1-1`. This doc is written to the REAL dir; orchestrator should fix the ROADMAP wording (ROADMAP is orchestrator-owned, D-11).
2. **Research floor optimism:** research §4 ~280–390 MiB steady-floor estimate is superseded by measurement (arena/baseline retention adds ~240–650 MiB). Waves 2–3 must not transcribe the research floor as a measured ceiling.
3. **Wayland input limitation:** live cutaway/section sessions could not be driven (native-Wayland window; no xdotool/hyprctl input injection available). Cutaway retention measured deterministically via inline test instead. If a live section session is ever required, a input-injection tool (ydotool/wlrctl) would need installing — out of scope this wave.

---

## 10. Run log references (committed sampler outputs)

All runs: release binary `./target/release/pulse-atlas`, `PULSE_MEM_BENCH=1 RUST_LOG=debug`, external 1 Hz sampler, SIGTERM exit 143 (clean). Logs retained under `/tmp/opencode/mem/` (run-a1/a2/a3/b-medium/c-low/e-coexist/default). Default-off proof: run without PULSE_MEM_BENCH logs 0 `mem sampler` lines and 2 info markers (`gpu resources ready`, `ui steady`).

**Gate status at measured HEAD:** `cargo fmt --all --check` ✓ · `cargo clippy --locked --workspace --all-targets -- -D warnings` ✓ · `cargo test --locked --workspace` ✓ (11 test binaries ok, 0 failed; exterior asset tests + simulation 5.04 L/min / 120/80 mmHg assertions intact). `git diff HEAD -- MODEL.md simulation/tests/model.rs` empty. Cargo.lock unchanged (zero new deps). Safety grep: unsafe/FFI/asm only at whitelist app/src/ui/mobile.rs:19 + app/src/lib.rs:63 (untouched).
