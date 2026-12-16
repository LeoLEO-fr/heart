# Phase 5: Runtime Memory Optimization (v1.1) — Research

**Researched:** 2026-12-16
**Domain:** Runtime RSS of the live release binary (wgpu/Vulkan + eframe/egui); CPU-side asset-decode caches vs GPU-side allocations
**Confidence:** HIGH for code/asset facts (measured from this codebase and the asset files this session); MEDIUM for wgpu/Vulkan memory-semantics claims (external knowledge; web verification unavailable this session — search returned HTTP 402); LOW for unverified ecosystem claims (KTX2 crates, f16 vertex support) — flagged, must be verified before any plan locks them.

<user_constraints>
## User Constraints (from 05-CONTEXT.md — locked decisions D-01..D-12)

- **D-01 (branch):** v1.1 work happens on `main` ONLY. The experiment branch (experiment/creative-evolution, cb15ce4) is out of scope; E-01/E-04 stay unmerged.
- **D-02 (baseline validity):** the 944 MB / 1.29 GB runtime figures were measured on the EXPERIMENT-BRANCH binary (cb15ce4). They are NOT a valid baseline for main. Phase 5 MUST re-measure the runtime baseline on main before any delta claim. The v1.0 mission never measured app runtime RAM (bench processes only: 13-99 MB).
- **D-03 (measurement method):** launch the release binary under the live compositor (Hyprland present); sample /proc/<pid>/status VmRSS + VmHWM every second; per-stage breakdown (atlas build → WGSL shader compile → GPU buffer upload → asset decode → UI steady) via staged instrumentation. Runs are SEQUENTIAL and ISOLATED (no concurrent heavy work). The resident CUDA inference engine (~18 GB RSS) contaminates windows — record it in every env block.
- **D-04 (safe Rust):** whitelist EXACTLY app/src/ui/mobile.rs:19 + app/src/lib.rs:63 (parallel-session-owned, never touch). Zero new unsafe/FFI/asm. Counting GlobalAlloc remains rejected (needs unsafe impl). RSS via /proc sampling only.
- **D-05 (physiology contract):** MODEL.md byte-identical; 5.04 L/min + 120/80 mmHg assertions intact; tests never weakened. Structural interface tests may be re-derived ONLY per the D-18 pinning pattern.
- **D-06 (measured claims):** every number measured or transcribed from a committed metrics doc; before/after per change; env metadata incl. global rustflags (-C target-cpu=native -C code-model=small, recorded NOT altered). No invented baselines.
- **D-07 (honest ceiling):** RAM-02 target is <= 400 MB max. If measurement shows the memory floor is higher, DOCUMENT the ceiling with measured evidence — do NOT claim success and do NOT fabricate.
- **D-08 (visual regression gate):** renderer/geometry changes must pass capture parity: SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored, sequential, parity 0.001, both theme variants. Capture tests overwrite shared PNGs under target/ — never concurrent with physics edits.
- **D-09 (lockfile):** Cargo.lock committed; --locked + --workspace on every cargo command.
- **D-10 (git):** local commits only; NO remote pushes, no force-push/reset/clean.
- **D-11 (commit discipline):** atomic commits per task; each plan writes a SUMMARY.md; STATE.md/ROADMAP.md are orchestrator-owned.
- **D-12 (leads, not conclusions):** the known memory leads are LEADS. The per-stage breakdown (RAM-01) decides what to target — measure first, optimize second.

### the agent's Discretion
Instrumentation design details (which stage markers, sampling cadence, in-process vs external sampler) — research recommends below; planner may adapt. Whether to adopt KTX2/f16 after measurement — recommendation only; D-15 justification burden applies to any new dependency.

### Deferred Ideas (OUT OF SCOPE)
Experiment-branch features (E-01 pool, E-04 leads); physiology formula changes; remote sync; weakening any test.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| RAM-01 | Runtime RSS baseline on the running release binary (startup + steady VmHWM/VmRSS), per-stage breakdown identifying top consumers | Consumer inventory (§2) names the candidates with file:line; measurement design (§5) gives the safe stage-breakdown method; §6 lists what must be measured before targeting |
| RAM-02 | Steady + peak RSS reduced to <= 400 MB where justified; measured before/after; honest ceiling if unreachable | Ranked techniques (§3) with impact estimates; memory-floor assessment (§4) gives the evidence-based ceiling reasoning for D-07 |
| RAM-03 | Zero new unsafe/FFI/asm; physiology contract byte-identical; gates green; capture parity preserved | Every recommended technique is safe-Rust and capture-neutral except flagged ones (§3 T4/T5, §4 pitfalls); no new dependencies recommended |
</phase_requirements>

## Summary

The ~944 MB steady / ~1.29 GB startup figures (experiment binary, D-02 — re-measure on main) are now explained by concrete, code-verified consumers. The dominant CPU-side consumer is NOT the procedural anatomy or the simulation — it is the embedded Grab3D assets: the two full-detail GLBs carry **4096×4096 JPEG textures** (measured from the asset files this session), and `exterior.rs` memoizes their decoded `RgbaImage` pixels in `OnceLock`s that can never be evicted. Each full-detail pixel set is 3 × 64 MiB = **192 MiB**; if both High variants (heart + cutaway) are visited, **384 MiB of pixels is retained permanently**, plus ~80 MiB of decoded mesh caches. The binary's ~60 MB of `include_bytes!` assets and ~5 MB of blood storage are minor by comparison; GPU buffers/textures are device-local VRAM and do not count toward RSS [MEDIUM — Vulkan semantics].

The startup peak is a transient story: JPEG decode intermediates + wgpu staging copies for the 64 MiB texture uploads + `mesh_clone` duplicates + the vessel-mesh CPU build (591,256 verts ≈ 38 MB, measured in v1.0 wave 1) all overlap at first High-realism load.

**Memory floor verdict (D-07):** with active-variant-only pixel eviction, steady-state lands around ~280–350 MB (estimate — must be measured), so **<= 400 MB steady is plausible**; the PEAK <= 400 MB constraint is the binding one and depends on measured wgpu staging/decode-intermediate behavior — an honest ceiling of ~450–650 MB peak is possible if staging is pooled or intermediates overlap. Measure first (D-12); KTX2 is the only technique that structurally removes the pixel burden but carries a dependency-justification burden (D-15) and visual-regression risk.

**Primary recommendation:** target the `exterior.rs` pixel/mesh `OnceLock` caches first (evictable, active-variant-only), verify with the stage breakdown, and treat KTX2/f16 as measurement-gated last resorts.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Asset decode / pixel caches | App CPU tier (`app/src/exterior.rs`) | — | Pure CPU-side `OnceLock` state; owns the biggest RSS consumer |
| GPU buffers / textures / pipelines | GPU tier (wgpu/Vulkan, device-local) | App tier (staging copies are CPU-side) | Device-local VRAM is NOT in RSS; only staging/host-visible copies and CPU duplicates matter |
| Procedural anatomy / simulation storage | Lib tier (`anatomy`, `simulation`) | App tier (Arc clones) | ~5 MB blood + ~10 MB atlas — small, and physiology-contracted; do not touch layout |
| UI state / egui atlas / fonts | Client tier (eframe/egui) | — | Small CPU-side font data; atlas texture is device-local |
| RSS measurement / stage breakdown | App-tier instrumentation (tracing + /proc) | External shell sampler (D-03) | Safe-Rust only; no counting allocator |

## Standard Stack / Dependencies

**No new dependencies are recommended for this phase.** The reduction techniques below are all std/wgpu-API-level changes (cache eviction, staging discipline, lazy construction). Any KTX2/basis addition would be a NEW dependency chain and must clear the v1.0 D-15 precedent: written measurement justification showing the RSS win exceeds the dependency cost before install (see §3 T4). Existing stack (verified present in `app/Cargo.toml`): `wgpu 24`, `eframe 0.31`, `gltf 1.4`, `image 0.25` (jpeg), `bytemuck`, `criterion 0.8` (dev, already locked).

**Package Legitimacy Audit:** N/A — zero packages proposed for install. If a later wave proposes KTX2 crates, run the slopcheck + registry gate at that time; the crate names below are `[ASSUMED]` (web verification was unavailable this session, HTTP 402) and MUST be verified against the registry + official docs before any plan locks them.

## 2. Consumer Inventory — where the memory actually goes (code evidence + sizes)

### 2.1 Measured facts from this session (asset files parsed directly; arithmetic derived)

Type sizes [VERIFIED: codebase]: `Vertex` = 4 × `[f32;4]` = **64 B** (`anatomy/src/mesh.rs:7-14`); `Cell` = 3 × `[f32;4]` = **48 B** (`simulation/src/blood.rs:24-30`); `Segment` = 64 B (`blood.rs:16-22`); `Run`/`Route` = 8 B (`blood.rs:36-46`).

GLB contents [VERIFIED: parsed `app/assets/*.glb` this session — accessor counts read from the JSON chunk]:

| Asset | File bytes | Vertices | Indices (tris×3) | Embedded JPEG textures |
|---|---|---|---|---|
| `human-heart.glb` | 27,236,652 | **425,440** | 2,400,000 | 3 × JPEG @ **4096×4096** (2.06 + 1.65 + 0.30 MB compressed) |
| `cutaway.glb` | 28,015,276 | **459,097** | 2,399,997 | 3 × JPEG @ **4096×4096** (1.88 + 1.54 + 0.30 MB) |
| `cutaway-medium.glb` | 2,087,980 | 54,716 | 167,997 | none |
| `overview.glb` | 1,818,752 | 46,303 | 168,000 | none |

Standalone JPEGs [VERIFIED: SOF marker parsed]: `color/normal/surface.jpg` and `cut-*.jpg` are all **1024×1024**.

Derived sizes [VERIFIED arithmetic from the above]:

- Decoded mesh per variant (vertices×64 + indices×4):
  - heart-full: 27,228,160 + 9,600,000 = **36,828,160 B ≈ 35.1 MiB**
  - cutaway-full: 29,382,208 + 9,599,988 = **38,982,196 B ≈ 37.2 MiB**
  - cutaway-medium: **≈ 4.0 MiB**; overview: **≈ 3.5 MiB**
  - **All four mesh caches if every variant is visited: ≈ 80 MiB retained.**
  - Sanity check: the v1.0 memoization bench measured the heart-cache cost at **+35,644 kB** (`02-METRICS-memoization.md`) — matches the 35.1 MiB arithmetic almost exactly. The model is validated.
- Decoded pixels per 4096² RGBA texture: 4096×4096×4 = **67,108,864 B = 64 MiB**.
  - `HIGH_HEART_PIXELS`: 3 × 64 MiB = **192 MiB**; `HIGH_CUTAWAY_PIXELS`: **192 MiB** → **384 MiB if both High variants are visited** (`exterior.rs:98-99`).
  - `CUT_MEDIUM_PIXELS` / `OVERVIEW_PIXELS`: 3 × (1024²×4 = 4 MiB) = **12 MiB each** (`exterior.rs:100-101`).
  - **Worst-case pixel retention: ≈ 408 MiB.**
- Vessel mesh [VERIFIED: v1.0 wave 1 measured capacity, `02-METRICS-allocations.md`]: 591,256 verts × 64 B = **37.8 MB** + 3,567,828 indices × 4 B = **14.3 MB** CPU-side during build; the GPU buffers themselves are device-local (not RSS).
- Blood storage [VERIFIED: `02-METRICS-routes.md`, deterministic `storage_bytes()`]: **4,426,712 B** (geometry 4,175,680 + runs 240,928 + routes 10,104); seeds 13,345 × 48 = **640,560 B**; guides ≈ parts × 48.
- Embedded assets in binary [VERIFIED: file sizes]: GLBs total **59,158,660 B** + JPEGs **1,180,905 B** ≈ **60.3 MB rodata** (binary is 76.15 MiB per Phase 1 baseline). These pages become RSS-resident only when touched (parse/decode reads them).
- WGSL sources: 12,624 B total (`frame.wgsl` 478 + `scene.wgsl` 10,659 + `flow.wgsl` 1,487) — shader compile is a small transient, NOT a major consumer.
- Eager procedural startup meshes (`renderer.rs:333-338`): `heart_interior`, `heart_shell` (97×73 grid ≈ 7,081 verts), `reference` (loft), `micro` (4 × 97×129 ≈ 49,732 verts ≈ 3.2 MB), `cells` (≈ 900 verts). CPU-side transient total **≈ 8–10 MB** [ESTIMATE]; uploaded to device-local GPU buffers.
- eframe/egui [ESTIMATE]: CPU-side font data (default fonts + Hack insert, `ui/mod.rs` `apply_style`) ≈ a few MB; egui texture atlas and swapchain/MSAA targets are device-local (1280×850 window, 4× MSAA, 24-bit depth — VRAM, not RSS). wgpu CPU-side structures (pipelines, bind groups, command buffers): tens of MB [ESTIMATE, unmeasured].

### 2.2 Where the caches live (code evidence)

- `app/src/exterior.rs:8-9` — `include_bytes!` GLB consts (rodata).
- `app/src/exterior.rs:94-101` — the eight `OnceLock` statics: 4 mesh caches (`HEART_FULL`, `CUTAWAY_FULL`, `CUTAWAY_MEDIUM`, `OVERVIEW_MESH`) + 4 pixel caches (`HIGH_HEART_PIXELS`, `HIGH_CUTAWAY_PIXELS`, `CUT_MEDIUM_PIXELS`, `OVERVIEW_PIXELS`). **OnceLock can never be cleared or dropped** — this is the structural root of the retention problem.
- `exterior.rs:103-108` `mesh_clone` — every `load()` call clones the cached mesh (transient duplicate ≈ 35–37 MiB per rebuild; freed after `Geometry::new` uploads, `renderer.rs:37-46`, so NOT steady-state, but it IS part of the startup/rebuild transient).
- `exterior.rs:110-114` `decode_jpeg` → `RgbaImage` (the 64 MiB buffers); `exterior.rs:116-140` `upload_texture` → `q.write_texture` (wgpu copies through a host-visible staging buffer — transient RSS [MEDIUM: wgpu staging semantics]).
- `exterior.rs:181-235` `load()` — per-call GPU texture upload stays (D-13 locked: caching covers PARSE/DECODE only); pixel caches are initialized per variant on first use and never evicted.
- `renderer.rs:400-412` `Draw::prepare` — `Model::new` rebuilds when `(realism, cutaway)` changes; both High variants' pixel sets coexist once both are visited. `renderer.rs:183` — High + non-cutaway also decodes `overview()` geometry.
- `renderer.rs:193, 417-424` — vessel geometry is already lazy per detail level (`[Option<Geometry>; 2]`, built on first use) — v1.0 work; modes do NOT duplicate vessel buffers beyond the two detail levels.
- `ui/mod.rs:129, 139` — `Atlas::build()` + `Blood::new()` at startup (small: atlas bench peak 74.9 MB shared with vessels; blood ≈ 5 MB).
- `realism.rs:23-33` — default on a 12-thread machine is **High** → first launch decodes the 4096² heart textures immediately. This is why the startup spike is asset-dominated.

### 2.3 Ranked consumer list (CPU-side RSS attribution)

| # | Consumer | Steady retention | Startup transient | Evidence |
|---|----------|------------------|-------------------|--------|
| 1 | `HIGH_*_PIXELS` RgbaImage caches (4096²×3 per variant) | **192 MiB per visited High variant; 384 MiB worst case** | + decode intermediates (image crate RGB→RGBA, ~64–128 MiB per texture) + staging copies | exterior.rs:98-99, 110-114; JPEG dims measured |
| 2 | Mesh `OnceLock` caches (4 variants) | **≈ 80 MiB** | + `mesh_clone` duplicates (35–37 MiB per rebuild) | exterior.rs:94-97, 103-108 |
| 3 | Vessel mesh CPU build | 0 (freed after upload; GPU buffer device-local) | **≈ 52 MB** (verts+indices) per detail build | mesh.rs:220 reserve; 02-METRICS measured 591,256 verts |
| 4 | Touched rodata assets (GLB/JPEG bytes) | up to ≈ 60 MiB (pages stay resident once read) | same | exterior.rs:8-9, 70, 161, 168, 223-234 |
| 5 | Blood + atlas + guides | ≈ 5–15 MiB | same | blood.rs storage_bytes 4.43 MB; ui/mod.rs:129,139 |
| 6 | eframe/egui fonts + wgpu CPU structures | ≈ 10–50 MiB [ESTIMATE — unmeasured] | + swapchain/pipeline build | ui/mod.rs apply_style; renderer.rs pipelines |
| 7 | GPU-side (textures, buffers, MSAA, atlas) | **0 RSS — device-local VRAM** | staging copies only (counted in #1) | Vulkan memory-type semantics [MEDIUM] |

**This inventory explains the 944 MB steady figure**: 384 (pixels) + 80 (meshes) + ~60 (rodata) + ~30–80 (wgpu/eframe overhead) ≈ 550–620 MiB minimum for a variant-visiting session — the remaining gap to 944 MB is allocator fragmentation, allocator growth headroom, and decode intermediates that VmHWM captured [ESTIMATE — must be confirmed by the breakdown; the experiment binary may also have visited more variants].

## 3. Ranked Reduction Techniques (for THIS codebase)

### T1 — Evictable pixel cache: keep only the ACTIVE variant's decoded pixels (TOP LEVER)
**What:** Replace the never-evictable `OnceLock<[RgbaImage; 3]>` pixel caches (`exterior.rs:98-101`) with a small variant-keyed cache (e.g. `std::sync::RwLock<Option<(VariantKey, [RgbaImage;3])>>` or a 4-slot table) that DROPS the pixel set when `(realism, section)` changes. `Mesh` caches can stay `OnceLock` (they are ~10× smaller) or get the same treatment.
**Impact:** −192 MiB (single High variant steady) up to **−384 MiB** (both High variants) [VERIFIED arithmetic from measured 4096² dims]. Also shrinks the startup peak if decode intermediates no longer accumulate across variants.
**Risks:** Re-decode on variant toggle = a one-off decode hitch (the D-13 memoization win was about repeated rebuilds; toggling realism/section is a deliberate user action, and re-decoding ONE variant costs ~2 s per the 17.99 ms→2.04 ms bench context scaled to full detail — measure, don't assume). `decode_path()` / `asset_decode` bench behavior must stay byte-identical (keep `HEART_FULL`/`heart_full()` as-is for the bench parity constant `Indices: 2,400,000`). Safe Rust: `RwLock`/`Option` swap only, no unsafe. Capture-neutral: pixels are byte-identical, so parity gate and PNGs are unaffected. Android cold-start precedent (D-13 "no pre-build") is respected — eviction REDUCES memory, the opposite direction.
**Dependency cost:** zero.

### T2 — Mesh cache trimming + upload-then-drop discipline
**What:** The 4 mesh `OnceLock`s retain ≈ 80 MiB once all variants are visited (`exterior.rs:94-97`). Either (a) apply the same active-variant eviction, or (b) keep all four (small) and instead ensure the `mesh_clone` transient (`exterior.rs:103-108`) is the ONLY duplicate — it already is: `Geometry::new` (`renderer.rs:37-46`) uploads then the cloned `Vec`s drop. Do NOT introduce a second retained copy.
**Impact:** −40 to −80 MiB steady [VERIFIED arithmetic].
**Risks:** Same toggle-hitch consideration; bench parity must be preserved. Low risk, moderate payoff.
**Dependency cost:** zero.

### T3 — Startup transient reduction (staged decode + prompt drop)
**What:** The 1.29 GB startup peak is transient overlap at first High load: JPEG decode intermediates + wgpu staging copies (64 MiB per `write_texture`, `exterior.rs:116-140`) + `mesh_clone` + vessel build (52 MB). Safe mitigations: (a) decode→upload→DROP each texture sequentially so intermediates don't overlap (already the code shape — verify wgpu doesn't pool/retain staging); (b) defer `overview()` geometry until heart-detail is first shown (`renderer.rs:183` — already conditional, keep); (c) defer cutaway-medium/overview asset decode until those variants are first used (already lazy via `get_or_init` — keep). What is NOT safely removable without measurement: the staging-buffer lifetime (wgpu-managed) and image-crate decode intermediates.
**Impact:** unknown until measured — this is exactly what the D-03 breakdown must quantify (§6). Estimated −100 to −300 MiB of PEAK if staging/intermediates are freed between textures [ESTIMATE — measure first].
**Risks:** Low if limited to ordering/drop discipline; any change to upload path touches the capture gate (D-08) — run parity after.
**Dependency cost:** zero.

### T4 — Texture compression (KTX2/Basis) — MEASUREMENT-GATED, dependency burden
**What:** GPU-side compressed textures (ASTC/ETC2/BC) would eliminate the CPU `RgbaImage` burden ENTIRELY: pixels never exist on CPU, decode happens on GPU, no staging copy of raw RGBA. Structurally the strongest fix for the #1 consumer.
**Impact (if adopted):** −192 to −384 MiB steady AND most of the decode/staging transient.
**Risks / costs:**
- **Dependency chain (D-15):** needs a KTX2 transmux/decoder crate (candidates like `basis_ref`/`transmux`/`ktx` are `[ASSUMED]` — web verification unavailable this session, HTTP 402; MUST verify existence, downloads, and postinstall scripts before any plan locks one). New lock packages = written measurement justification required, exactly per the v1.0 `criterion` precedent.
- **Visual regression:** compressed textures sample differently from JPEG-decoded RGBA → PNG output changes. The 0.001 parity gate (`assert_parity`, `renderer.rs:529-556`) compares PARTICLE positions only — it will NOT catch texture-pixel differences. Visual review beyond the gate is required (D-08).
- **wgpu support:** compressed texture formats on Vulkan (e.g. `BC_ASTC_4x4`) — `[ASSUMED]`, unverified this session; must be checked against wgpu 24 docs before planning.
- Asset pipeline change: GLB textures would need pre-conversion to KTX2 (build-time tooling, new asset artifacts).
**Recommendation:** research-only now; adopt ONLY if the measured floor after T1–T3 still exceeds 400 MB AND the written justification clears D-15.

### T5 — f16 vertices — LOW priority, two open questions
**What:** Halve vertex buffer bytes (vessels 37.8→18.9 MB; heart-full mesh cache 27.2→13.6 MB).
**Risks:** (a) f16 quantization of position/normal/meta changes shader inputs → visual regression; the 0.001 parity gate is particle-only and would not catch it. (b) wgpu vertex-attribute f16 support is doubtful — `[ASSUMED]`, unverified (web search failed this session); Vulkan has no standard f16 vertex format, so it would need u16 packing + shader-side decode = shader changes + constant-sync test (`wgsl_matches_rust_constants`) implications. (c) GPU-side buffers are device-local — f16 does NOT reduce RSS for the GPU buffers, only the CPU caches (~40 MiB). Poor payoff/risk ratio. **Do not pursue unless the breakdown shows mesh caches are top consumers AND f16 support is verified.**

### T6 — Buffer sharing / dedup — already largely done
Low and Medium share vessel geometry via the lazy `vessels[detail]` table (`renderer.rs:193, 417-424`, landed in v1.0). Blood buffers are shared across modes via `Arc`. Little remaining headroom here.

### T7 — egui atlas / font tuning — small win
`apply_style` (`ui/mod.rs`) inserts the Hack font into `FontDefinitions::default()`. eframe `default_fonts` ships several fonts; restricting `FontDefinitions` to the used families could save a few MB of CPU font data [ESTIMATE — low impact, low risk]. The atlas texture itself is device-local (not RSS). Measure before claiming.

### T8 — Shader compile / pipeline caching — negligible
WGSL sources total 12.6 KB; pipelines use `cache: None` (`renderer.rs`). Compile artifacts are a small transient. Not a target.

### Anti-Patterns to Avoid
- **Never touch `simulation/` storage layout for memory wins** — `Segments` representation is pinned by structural tests (D-18 re-derivation only for justified changes); blood is ~5 MB, not worth the physiology risk.
- **Do not downscale the 4096² textures to 2048²** as a "quick win" — it changes rendered output (visual regression beyond the parity gate) and is an asset-pipeline change, not a code optimization.
- **Do not add a counting `GlobalAlloc`** (rejected, needs `unsafe impl`, D-04).
- **Do not pre-build/decache assets at startup** — contradicts D-13 and Android cold-start precedent.

## 4. Memory Floor Assessment (D-07 — honest, evidence-based)

**Floor components (steady-state, CPU-side, after T1+T2 eviction to active-variant-only):**

| Component | Size | Basis |
|---|---|---|
| Active High pixel set (one variant) | 192 MiB | VERIFIED arithmetic (3 × 4096² × 4 B) |
| Active mesh cache (one variant) | ~35–39 MiB | VERIFIED arithmetic |
| Blood + atlas + guides | ~10–15 MiB | VERIFIED (blood 4.43 MB) + ESTIMATE (atlas) |
| Touched rodata assets | ~30–60 MiB | ESTIMATE (pages resident when read) |
| wgpu/eframe CPU overhead + fragmentation | ~30–80 MiB | ESTIMATE — unmeasured; the breakdown must confirm |
| **Steady floor estimate** | **~280–390 MiB** | sum of above |

**Verdict on <= 400 MB:**
- **Steady <= 400 MB: PLAUSIBLE** with T1+T2 (one High variant active). If the user visits both High variants without eviction, steady is ~570 MiB+ — eviction is mandatory, not optional.
- **Peak <= 400 MB: the binding constraint, UNRESOLVED.** The first High load transient (decode intermediates + staging + clone + vessel build) stacks on top of the retained baseline. If wgpu frees/pools staging between the three 64 MiB uploads and image-crate intermediates drop promptly, peak ≈ baseline + ~200 MiB transient ≈ 480–590 MiB → **above 400**. If staging is retained or intermediates overlap across textures, higher. **The honest ceiling may therefore be ~450–650 MB PEAK even after T1–T3**, unless staged/chunked texture upload or KTX2 (T4) is adopted. This must be MEASURED (§6 item 4) before any success claim — exactly the D-07 scenario.
- **What would make 400 MB peak reachable:** T4 (KTX2) removes the pixel/staging burden structurally; or deferring ALL texture decode until the first frame is painted (staged loading) so the transient doesn't stack with UI steady-state. Both carry risk/dep cost — measurement decides.

**Do NOT claim 400 MB is unreachable from this research** — the floor is an estimate; the Phase 5 breakdown is the authority (D-02/D-12). This section gives the planner the arithmetic to sanity-check measured results, not a verdict to transcribe.

## 5. Recommended Safe Instrumentation Design (D-03/D-04)

**Goal:** per-stage RSS breakdown (atlas build → shader compile → GPU buffer upload → asset decode → UI steady) WITHOUT unsafe, WITHOUT new deps, WITHOUT counting allocators.

**Recommended: in-process stage sampler + tracing markers, env-gated.**

1. **Stage markers via `tracing::info!`** at existing construction points (additive log lines only):
   - `ui/mod.rs:129` after `Atlas::build()` (already logged "built procedural anatomy")
   - `ui/mod.rs:139` after `Blood::new()`
   - `renderer.rs:211` `Gpu::new` end (shader compile + eager meshes + buffers done)
   - `renderer.rs:406` first `Model::new` (GLB parse + mesh clone + JPEG decode + texture upload done)
   - `renderer.rs:417` first vessel build
   - first completed `update()` frame → "UI steady"
2. **RSS sampler thread** (cfg(unix), gated by `PULSE_MEM_BENCH=1`): a `std::thread` that every ~250 ms reads `/proc/self/status` (`VmRSS`, `VmHWM`) with `std::fs::read_to_string` and logs via `tracing` with timestamps. Zero unsafe, zero deps, off by default so normal runs are unaffected. Alternatively log RSS synchronously at each stage boundary (simpler, no thread) — both are safe; the thread catches transients BETWEEN boundaries.
3. **External 1 Hz sampler per D-03:** shell loop polling `/proc/<pid>/status` while the release binary runs under Hyprland; correlate with tracing timestamps. This is the authoritative D-03 method; the in-process sampler adds stage-boundary resolution the external loop can't.
4. **Variant attribution:** a small additive safe function returning retained-cache bytes (the `storage_bytes()` pattern from `blood.rs:54-59`, extended to exterior cache sizes) logged at steady-state — deterministic arithmetic that complements RSS and proves WHICH OnceLocks are populated (answers "did both High variants coexist?").
5. **Dedicated bench-style harness (optional):** extend the `asset_decode` bench pattern to build stages incrementally and print VmHWM at each stage — good for deterministic before/after pairs, but it does NOT reproduce eframe/window overhead, so it complements (not replaces) the live-binary runs.

**Why not counting GlobalAlloc:** rejected (D-04, needs `unsafe impl`). **Why not eframe internals:** no safe API for allocator introspection.

## 6. What the Breakdown MUST Measure Before Any Optimization Is Chosen (D-12)

1. **Re-measure on main (D-02):** startup VmHWM + steady VmRSS of the live release binary on current main HEAD — NOT the experiment binary's 944 MB/1.29 GB. Record rustc/cargo/GPU/rustflags env + CUDA-engine contamination per D-03/D-06.
2. **Per-stage breakdown:** RSS at each §5 marker, sequentially and isolated.
3. **Variant coexistence:** which pixel/mesh caches are populated at steady-state for each realism/section combination (High-heart, High-section, Medium, Low) — this decides whether T1 eviction is worth −192 or −384 MiB.
4. **Transient anatomy of the first High load:** whether wgpu staging buffers are freed/pooled between the three 64 MiB `write_texture` calls, and the magnitude of image-crate decode intermediates. This decides the PEAK floor (§4) and whether T3 ordering helps.
5. **CPU-vs-GPU split:** confirm that the GPU-side textures/buffers (3 × 64 MiB textures, vessel buffers) do NOT appear in RSS — if they DO (e.g., via mapped/staging retention), the technique ranking changes.
6. **Allocator headroom:** steady VmRSS vs sum-of-known-consumers gap (fragmentation/growth) — decides whether cache eviction alone reaches the target or whether allocator behavior dominates.

**Only after 1–6 are recorded may a wave target be chosen** (D-12: leads → measured consumers → targets).

## 7. Pitfalls

### Pitfall 1: The 0.001 parity gate is PARTICLE-only — it will not catch visual regressions
**What goes wrong:** `assert_parity` (`renderer.rs:529-556`) compares GPU vs CPU particle centers/oxygen at 0.001. Texture-pixel changes (KTX2, downscaling) and vertex-precision changes (f16) alter RENDERED PNGs but pass the gate silently.
**Avoid:** treat capture PNGs as a visual-review artifact for any texture/vertex change; run both theme variants (D-08); never claim "parity preserved" from the numeric gate alone when pixels change.

### Pitfall 2: VmHWM is monotonic — per-stage breakdown needs VmRSS
**What goes wrong:** VmHWM only rises; a stage-by-stage table built from VmHWM shows nothing about intermediate stages.
**Avoid:** sample VmRSS at stage boundaries (in-process sampler or external loop); use VmHWM only for the peak figure.

### Pitfall 3: Device-local VRAM is not RSS [MEDIUM — Vulkan semantics]
**What goes wrong:** attributing the 3 × 64 MiB GPU textures, vessel buffers, MSAA targets, or egui atlas to the RSS numbers leads to optimizing the wrong tier.
**Avoid:** the breakdown must confirm the CPU/GPU split (§6 item 5). Only host-visible/staging memory and CPU duplicates count toward VmRSS.

### Pitfall 4: OnceLock is irreversible — eviction is a structural change
**What goes wrong:** "just clear the cache" is impossible with `OnceLock`; naive replacements can break the `decode_path` bench parity (constant `Indices: 2,400,000`) or the D-13 locked semantics.
**Avoid:** keep `HEART_FULL`/`heart_full()` intact for the bench; evict only the PIXEL caches (or use a variant-keyed table); re-run `asset_decode` bench to prove parity.

### Pitfall 5: Measurement contamination
**What goes wrong:** the resident CUDA inference engine (~18 GB RSS) and concurrent heavy work distort RSS/latency (documented in v1.0 metrics).
**Avoid:** sequential, isolated runs; adjacent in-session before/after pairs; record contamination in every env block (D-03/D-06).

### Pitfall 6: Capture tests race
**What goes wrong:** capture overwrites shared PNGs under `target/`; running concurrently with physics edits or other captures corrupts the gate.
**Avoid:** sequential capture runs only; never concurrent with edits that change physics (AGENTS.md; D-08).

### Pitfall 7: Physiology contract proximity
**What goes wrong:** memory work near `simulation/` (segments layout, Cell layout) can break the 5.04 L/min / 120/80 mmHg assertions or pinned structural tests.
**Avoid:** keep all memory work in `app/` (exterior/renderer/ui); blood is ~5 MB — not worth touching. MODEL.md byte-identical throughout.

### Pitfall 8: target-cpu=native rustflags
**What goes wrong:** global rustflags (`-C target-cpu=native -C code-model=small`) affect binary layout/perf; "optimizing" build flags mid-phase invalidates before/after comparability.
**Avoid:** record, do NOT alter (D-06); any before/after pair must share identical rustflags.

### Pitfall 9: Default realism is High on this machine
**What goes wrong:** `realism.rs:23-33` picks High on >4 threads → first launch immediately decodes 4096² textures; baseline runs must record the realism preset (preferences file) or the "steady" figure conflates variants.
**Avoid:** pin/record the realism setting per measurement run; test Low/Medium/High separately.

### Pitfall 10: Android/iOS cold-start precedent
**What goes wrong:** eviction adds decode-on-toggle cost; the shared `lib.rs` code targets Android where D-13 rejected pre-build for cold start.
**Avoid:** eviction reduces memory (safe direction); verify toggle-hitch cost is acceptable on desktop measurements; no platform-specific behavior changes.

## Project Constraints (from AGENTS.md)

- Workspace: `anatomy`/`simulation`/`app`; bare cargo only touches `app` — pass `--workspace` (D-09).
- Gates: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`.
- Capture tests: `#[ignore]`, Vulkan ICD needed, no window server; `SMALL=1`, `PULSE_CPU=1`, `PULSE_THEME=light` (separate PNGs), `PULSE_PHONE`, `PULSE_TEST_GREEK`; compute adapters compare GPU vs CPU — never run concurrently with physics edits.
- Shaders: `frame.wgsl` prelude shared by `scene.wgsl` + `flow.wgsl` — edits affect both passes (relevant if T5 f16 touches shaders).
- MODEL.md contract before any physiology-adjacent change.
- `Cargo.lock` committed; local commits only.
- Safe-Rust whitelist: `app/src/ui/mobile.rs:19` + `app/src/lib.rs:63` — verified present, never touch.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Vulkan ICD (RTX 3060, driver 620.85.02) | Capture gate, GPU runs | ✓ (Phase 1 baseline) | — | CPU renderer (`PULSE_CPU=1`) for parity checks |
| /proc filesystem | RSS sampling (D-03/D-04) | ✓ (Linux) | — | none needed (Linux target) |
| Hyprland compositor | D-03 live-compositor runs | ✓ (per D-03) | — | offscreen capture harness as fallback |
| Criterion 0.8 | bench parity checks | ✓ (locked) | 0.8.2 | — |

Missing dependencies with no fallback: none identified.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | cargo test (workspace), criterion 0.8.2 for benches |
| Config file | none — Cargo.toml `[[bench]] asset_decode`; capture tests `#[ignore]` |
| Quick run command | `cargo test --locked -p pulse_atlas` |
| Full suite command | `cargo test --locked --workspace` + `cargo clippy --locked --workspace --all-targets -- -D warnings` + `cargo fmt --all --check` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| RAM-01 | Stage breakdown + baseline on main | manual-only (live-process measurement; not unit-testable) — justification: RSS of a windowed process requires the real binary + /proc sampling per D-03 | shell sampler loop + tracing output → `05-METRICS-runtime-baseline.md` | ❌ Wave 0 (instrumentation) |
| RAM-02 | RSS reduction before/after | manual-only (measurement) + deterministic cache-size assertions where addable | before/after VmHWM/VmRSS pairs, adjacent in-session | ❌ Wave 0 |
| RAM-03 | No unsafe; physiology intact; gates; parity | automated | `cargo test --locked --workspace`; `cargo test --locked capture -- --ignored` (sequential, both themes); unsafe grep (whitelist only); `git diff HEAD -- MODEL.md simulation/tests/model.rs` empty | ✅ existing tests; capture ❌ run manually per D-08 |

### Sampling Rate
- Per task commit: quick gates (`fmt`/`clippy`/`test --workspace`).
- Per wave merge: full suite + capture parity (renderer/geometry-touching waves only).
- Phase gate: full suite green + VERIFICATION.md with RAM verdicts.

### Wave 0 Gaps
- [ ] Stage-marker instrumentation + env-gated RSS sampler (RAM-01 prerequisite)
- [ ] Cache-size introspection helper (deterministic attribution, `storage_bytes` pattern)
- [ ] Baseline re-measurement run on main HEAD (D-02) before any delta claim

## Security Domain (ASVS level 1, security_enforcement=true)

Offline educational simulator: no network, no auth, no user data, no crypto. Relevant categories: **V5 Input Validation** — N/A (no external input beyond UI events and env vars; env parsing is `var_os`/`try_from_default_env`, already safe). **V2/V3/V4/V6** — N/A. Threat surface for this phase is correctness regressions (parity/physiology), not security. No hand-rolled crypto anywhere; nothing to add.

## Sources

### Primary (HIGH confidence — measured this session)
- Codebase reads: `app/src/exterior.rs`, `app/src/renderer.rs`, `app/src/lib.rs`, `app/src/main.rs`, `app/src/ui/mod.rs`, `app/src/ui/panels.rs`, `app/src/capture.rs`, `app/src/realism.rs`, `anatomy/src/mesh.rs`, `anatomy/src/lib.rs`, `simulation/src/blood.rs`, `app/Cargo.toml`
- Asset files parsed directly: GLB JSON-chunk accessor counts + bufferView image sizes for all 4 GLBs; JPEG SOF markers for all 6 standalone JPEGs and 6 embedded JPEGs
- Committed metrics docs: `.planning/baselines/phase1-baseline.md`, `02-METRICS-memoization.md`, `02-METRICS-allocations.md`, `02-METRICS-routes.md`
- Planning docs: `.planning/ROADMAP.md` (Phase 5), `.planning/REQUIREMENTS.md` (RAM-01/02/03), `05-CONTEXT.md` (D-01..D-12), `AGENTS.md`

### Secondary (MEDIUM confidence)
- Vulkan memory-type semantics (device-local VRAM not in process RSS; wgpu staging buffers host-visible) — training knowledge; web verification unavailable this session (HTTP 402). Planner should verify against wgpu 24 / Vulkan docs before locking a technique that depends on it.

### Tertiary (LOW confidence — flagged, verify before planning)
- KTX2/Basis Rust crate names and wgpu compressed-texture-format support on Vulkan — `[ASSUMED]`, unverified.
- f16 vertex-attribute support in wgpu — `[ASSUMED]`, unverified; likely unsupported natively (shader-side decode would be required).
- egui/wgpu CPU-overhead magnitudes (~10–80 MiB) — `[ASSUMED]` estimates; the breakdown must measure them.

## Metadata

**Confidence breakdown:**
- Consumer inventory (sizes/counts): HIGH — measured from asset files + code arithmetic, cross-checked against the v1.0 +35,644 kB memoization figure
- Reduction techniques: HIGH for T1–T3 (code-grounded, safe), MEDIUM for impact magnitudes (estimates), LOW for T4/T5 ecosystem claims
- Memory floor: MEDIUM — arithmetic-backed but the peak transient is unmeasured; D-07 verdict requires the Phase 5 breakdown
- Pitfalls: HIGH (all code-grounded)

**Research date:** 2026-12-16
**Valid until:** ~2026-01-15 (30 days; re-verify if wgpu/eframe versions change or if the breakdown contradicts the inventory)

**Assumptions Log (for planner/discuss confirmation):**
| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Vulkan device-local memory not counted in process RSS | §2.3, §4, Pitfall 3 | If wrong, GPU-side optimizations matter and the ranking changes |
| A2 | wgpu `write_texture` staging copies are host-visible and transient | §2.3, §3 T3, §4 | Peak-floor estimate wrong; T3 value changes |
| A3 | KTX2 crate ecosystem + wgpu compressed-texture Vulkan support | §3 T4 | T4 infeasible; floor stays higher |
| A4 | wgpu f16 vertex attributes unsupported | §3 T5 | T5 becomes viable (still parity-risky) |
| A5 | wgpu/eframe CPU overhead ~10–80 MiB | §4 floor | Floor estimate shifts; 400 MB feasibility changes |
| A6 | Image-crate JPEG decode intermediates ~64–128 MiB per 4096² texture | §2.2, §4 | Transient estimate shifts |