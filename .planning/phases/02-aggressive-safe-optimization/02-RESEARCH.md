# Phase 2: Aggressive Safe Optimization - Research

**Researched:** 2026-12-16
**Domain:** Rust/wgpu performance & memory optimization of an existing offline simulation (safe-Rust-only mission)
**Confidence:** HIGH (code read + locally measured on this machine), with flagged human-judgment items

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
- **D-01:** Optimization groups target the hotspots verified in `.planning/codebase/CONCERNS.md`: (a) full per-frame seed-buffer upload in `app/src/renderer.rs` `Draw::prepare`, (b) route indirection `segments[routes[k]]` in the `app/src/flow.wgsl` compute kernel, (c) model/geometry rebuilds stalling inside the render callback, (d) duplicated CPU/GPU `Cell::advance` implementations (`simulation/src/blood.rs` vs `app/src/flow.wgsl`) as a maintainability/drift risk, plus allocation reduction in the four benched hot paths (blood init, CPU particles, atlas build, vessel mesh).
- **D-02:** Every optimization is measured against the Phase 1 baseline protocol (`.planning/baselines/phase1-baseline.md`): same Criterion workload constants, full statistical run as the phase-gate measurement, sequential runs (never concurrent), environment metadata recorded. Before/after numbers per group; only comparable, actually measured values enter the report.
- **D-03:** Physiology contract invariant: `MODEL.md` + `simulation/tests/model.rs` (5.04 L/min, 120/80 mmHg) byte-identical unless a deliberate model change is justified — none planned in this phase.
- **D-04:** SAFE RUST ONLY — no unsafe blocks, unsafe fn, FFI, or inline assembly anywhere. Improvements via safe means: data layout, algorithmic complexity, ownership/borrowing, removing copies, safe parallelism.
- **D-05:** Each optimization group = atomic commit(s) with written justification + measured before/after. No blind rewrites — "do not rewrite code merely because a different implementation looks more sophisticated." Do not delete or weaken tests.
- **D-06:** Dependency audit (DEP-01): inspect usage of every dependency; remove unused overhead with justification; any added dependency needs written justification (precedent D-10: criterion minimal features).
- **D-07:** Release-profile tuning (BUILD-01): evaluate LTO (thin vs fat), codegen-units, opt-level; measure binary size, build time, and benchmark impact; keep only justified settings. Honest reporting note: the binary is GLB-asset-dominated (~76 MiB), so code-size deltas will be marginal against asset bulk.
- **D-08:** Capture tests (GPU-vs-CPU particle integration, `#[ignore]`, Vulkan ICD available on this machine) run after physics/render-adjacent changes, sequentially, never concurrently with bench runs.
- **D-09:** Concurrency: investigate parallelism only where safe and beneficial; avoid introducing unnecessary synchronization; evaluate async overhead.
- **D-10:** Gates after every change group: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` (VER-01). Cargo.lock committed with dependency changes; `--locked` everywhere.

### the agent's Discretion
- Which optimization groups to pursue and in what order, based on research + measured impact. Prioritize measurable engineering improvement over diff size or commit count.

### Deferred Ideas (OUT OF SCOPE)
- New features, prototypes, creative experimentation — Phase 4, on `experiment/creative-evolution` branch only.
- iOS/Metal and Android port divergence handling — other sessions own those; merge-only workflow, no rebase/force-push here.
- Remote pushes — forbidden by the mission.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PERF-02 | Hot-path optimizations land with measured before/after improvement and no test regressions | Measured hotspot quantification (§Per-frame upload volumes, §Route indirection); before/after protocol (§Measurement Protocol); regression gates = model tests + capture parity |
| MEM-01 | Heap allocation/copy reduction in hot paths, measured (allocation counts/bytes where tooling available) | Allocation sites enumerated with line refs (§Allocation Reduction); safe-tooling limit documented: exact alloc counts need unsafe GlobalAlloc (rejected Phase 1 D-08) → measure via storage_bytes + VmHWM + reserve-driven capacity |
| MEM-02 | Peak resident memory measured for benchmark workloads and reduced where justified | Baseline VmHWM figures (19,848/24,488/74,908 kB); routes-buffer restructuring = 3.03 MB → ~10 KB measurable reduction; bench VmHWM prints already wired |
| DEP-01 | Dependency audit completed; removals/additions justified in writing | Full direct-dependency usage audit with grep evidence (§Dependency Audit): zero unused direct deps; additions (rayon) need written justification |
| BUILD-01 | Release profile tuning (LTO, codegen-units) evaluated with binary-size and build-time measurements | Current stock profile verified empirically (rustc flags); levers + GLB-dominated caveat + global rustflags finding (§Release Profile) |
| SAFETY-01 | No unsafe blocks, unsafe fn, FFI, or inline assembly anywhere in changed code | Two pre-existing unsafe sites documented (mobile.rs:19 iOS cast, lib.rs:63 no_mangle attr); grep gate whitelists exactly those two (§Security Domain) |
| VER-01 | fmt/clippy/test green after each change group | Gate commands per AGENTS.md; capture-test gating after physics/render groups (§Validation Architecture) |
</phase_requirements>

## Summary

Phase 2 optimizes an existing, verified-safe Rust workspace (anatomy/simulation/app) under a hard safe-Rust rule. The Phase 1 baseline gives authoritative before-numbers: blood_init 5.7454 ms, cpu_particles 93.591 ms (~85.6M cells/s), atlas_build 2.7096 ms, mesh_vessels 27.891 ms; peak RSS 19,848/24,488/74,908 kB; clean-build 60.55 s; binary 79,855,568 B (not stripped, GLB-dominated). This research read the actual hot-path code and measured the data shapes locally (HEAD fd6e630): **3,999 parts, 65,245 geometry segments (4,175,680 B), 757,685 route entries (3,030,740 B), 13,345 seed cells (640,560 B), total storage 7,206,420 B — matching the baseline's printed constant exactly.**

Three findings reshape the optimization targets versus the CONCERNS.md framing:

1. **The "full per-frame seed-buffer upload" only exists on the CPU-fallback path.** With GPU compute available, `Draw::prepare` uploads just the 288 B Frame uniform per frame (renderer.rs:426) plus 6,336 B of microscopy instances (renderer.rs:424); the instances buffer is updated in-place by the compute shader (renderer.rs:444). The 640,560 B/frame upload (renderer.rs:449) and the CPU advance loop (~156 µs/frame from the bench) occur only when `compute.is_none()` (downlevel adapter, `PULSE_CPU=1`, or storage-limit gating at ui/mod.rs:140-149). Reset uploads seeds once (renderer.rs:432). Optimizing the fallback path matters for CPU-only machines and the Android/software-compute case; on this RTX 3060 the GPU path is already upload-light.
2. **The routes indirection is real but its cost is structural, not random-access.** Routes are 757,685 u32 entries — 42% of storage bytes, ~11.6× duplication over the 65,245 shared geometry segments (blood.rs:73-74, :109 re-extend shared ranges per route occurrence). Within a route, geometry indices are contiguous, so the `segments[routes[k]]` gather (flow.wgsl:16, :28) is sequential per cell walk. The measurable win is **memory**: replacing per-entry routes with a per-route-pair (base, len) table shrinks 3,030,740 B → ~10 KB (1,263 route pairs × 8 B) and removes one indirection load per step. Caveat: GPU kernel latency is NOT measurable with the current CPU-only bench harness — such a change is justified by measured memory reduction + capture-test parity, not by a latency number.
3. **The build environment has a hidden global factor:** `~/.cargo/config.toml` sets `rustflags = ["-C","target-cpu=native","-C","code-model=small"]` (user-global, verified by inspecting the actual rustc invocation). The release profile is stock (verified: rustc gets `-C opt-level=3 -C embed-bitcode=no`, no codegen-units/lto flags). BUILD-01 comparisons stay valid only if this config persists; record it in Phase 2 environment metadata.

**Primary recommendation:** Pursue five measured groups in impact order — (1) allocation reduction via reserve/pooling in the four benched paths (safe, low-risk, directly MEM-01), (2) routes→route-table restructuring (largest measurable memory win, needs capture parity + human sign-off), (3) render-callback rebuild mitigation via memoized GLB parse/texture decode (pure win, no behavior change), (4) dependency audit confirming zero unused direct deps, (5) release-profile evaluation with the GLB-dominated caveat stated honestly. Enforce CPU/GPU advance equivalence with a constant-sync test + Cell::advance edge-case unit test (no FFI/unsafe).

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Particle advection (CPU) | simulation lib (`Cell::advance`, blood.rs:169) | app render callback (fallback branch, renderer.rs:447-449) | Physics lives in simulation; app only orchestrates upload |
| Particle advection (GPU) | app WGSL compute (flow.wgsl) | — | GPU-only path; parity enforced by capture test |
| Per-frame buffer uploads | app renderer (`Draw::prepare`, renderer.rs:385) | simulation data (`Blood::seeds`) | wgpu queue writes are app-tier; data ownership stays in simulation |
| Route/segment data layout | simulation lib (`Segments`, blood.rs:31-48) | app WGSL bindings | Layout is shared contract; both tiers must agree (parity) |
| Mesh/graph construction | anatomy lib (mesh.rs, lib.rs, network.rs) | app (Geometry::new upload) | Procedural generation is anatomy-tier; GPU upload is app-tier |
| GLB parse / texture decode | app exterior.rs (parse:45, decode:54, load:86) | — | Embedded assets are app-only |
| Memory metrics | bench harness (common.rs VmHWM/statm) | — | Measurement instrument, std-only safe |
| Physiology contract | simulation lib + tests/model.rs + MODEL.md | — | Invariant; untouched this phase |

## Standard Stack

No new runtime dependencies are recommended by default. The existing stack is already minimal and verified:

### Core (existing, all verified in use)
| Library | Version (Cargo.lock) | Purpose | Status |
|---------|---------|---------|--------|
| wgpu | 24.0.5 | GPU rendering/compute; `default-features=false, features=["wgsl"]` — wgsl enables the naga WGSL frontend needed for `include_str!` shader sources [VERIFIED: registry Cargo.toml features table] | Keep |
| eframe | 0.31.1 | Window/egui loop; `default-features=false` + wgpu/default_fonts/x11/wayland | Keep |
| glam | 0.30.10 | Vec3 math in anatomy/simulation | Keep |
| bytemuck | 1.25.2 | Pod/Zeroable for Segment/Cell/Vertex/Frame GPU structs | Keep |
| gltf | 1.4.1 | Embedded GLB parse; `features=["utils"]` where **utils = [] (empty feature)** — already minimal, pulls no import/image/base64 chain [VERIFIED: registry gltf-1.4.1/Cargo.toml] | Keep |
| image | 0.25.10 | JPEG decode only (`features=["jpeg"]`), used at exterior.rs:139 | Keep |
| tracing / tracing-subscriber | 0.1 / 0.3 | Logging; env-filter feature used (lib.rs:29-53) | Keep |
| criterion | 0.8.2 (dev) | Bench harness, `cargo_bench_support` only (Phase 1 precedent) | Keep |
| pollster / png | 0.4.0 / 0.17.16 (dev) | Capture test async + PNG write (capture.rs:20-23, :260-261) | Keep |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| std::thread scoped parallelism | rayon 1.12.0 | rayon verified present on crates.io via `cargo search`, but adding it violates the D-06 justification burden and re-introduces the dep chain criterion's minimal-features deliberately avoided. **Not recommended by default**; if pursued, needs written justification + checkpoint:human-verify. |
| Memoized GLB parse | Pre-build all model variants at startup | Startup cost shifts to cold start (Android concern per CONCERNS.md); memoization is the pure win. Human judgment on whether pre-building is acceptable. |

## Package Legitimacy Audit

Phase 2 recommends **zero new packages by default**. Registry verification performed via `cargo search` + local registry-cache inspection (Rust ecosystem; slopcheck is npm/pip-oriented and not applicable here — graceful degradation noted):

| Package | Registry | Age/Downloads | Source Repo | Verdict | Disposition |
|---------|----------|---------------|-------------|---------|-------------|
| rayon | crates.io | 1.12.0 current (`cargo search rayon`) | github.com/rayon-rs/rayon | exists, legitimate | **Not recommended** — no justification burden satisfied; only add with written justification + checkpoint |

No packages removed. All existing direct dependencies have ≥1 verified use site (§Dependency Audit). If the planner adds anything, gate each install behind `checkpoint:human-verify` per D-06.
## Architecture Patterns

### Per-frame upload volumes (measured, HEAD fd6e630)

Data shapes measured locally via a temporary read-only probe (deleted; repo verified clean):

| Buffer | Size | Per-frame traffic | Code path |
|--------|------|-------------------|-----------|
| Frame uniform | 288 B (vp 64 + 6×vec4f 96 + landmarks 128) | **288 B/frame always** | renderer.rs:426 `q.write_buffer(&g.frame, ...)` |
| instances (seeds) | 13,345 × 48 B = **640,560 B** | GPU path: **0 B/frame** (compute updates in-place, renderer.rs:444, 209 workgroups of 64). CPU fallback: **640,560 B/frame** (~38.4 MB/s at 60 fps). Reset: one-shot 640,560 B (renderer.rs:432) | renderer.rs:432, :449 |
| micro_instances | 132 × 48 B = 6,336 B | 6,336 B/frame **only in Microscopy mode** | renderer.rs:424 |
| segments geometry | 65,245 × 64 B = 4,175,680 B | static (created once in Gpu::new) | renderer.rs compute setup |
| routes | 757,685 × 4 B = **3,030,740 B** | static — but 42% of storage bytes; restructuring target | blood.rs:73-74, :109 |

Safe wgpu APIs for partial updates: `queue.write_buffer(buffer, offset, data)` already supports offset/length (full-buffer writes today; partial writes are possible but the compute path needs no per-frame CPU upload at all). Buffer mapping ranges (`create_buffer` + `mapped_at_creation: false` + `get_mapped_range`) are used safely in `assert_parity` (renderer.rs:524) and capture.rs — no new mapping patterns needed.

**Key insight:** on a compute-capable adapter the upload path is already optimal (288 B/frame). The optimization lever for D-01(a) is the **CPU-fallback path**: throttle/avoid the full 640,560 B write-back, or optimize the CPU advance loop (which the cpu_particles bench measures: 93.591 ms / 600 frames ≈ 156 µs/frame for 13,345 cells).

### Route indirection restructuring (D-01(b)) — measured memory case

Current layout: `routes: Vec<u32>` maps route-array index → geometry index (blood.rs:44 `Segments::index`). 757,685 entries duplicate shared geometry ranges ~11.6× (each vessel appears in many route pairs via `ranges[id]` dedup at blood.rs:73-74). Within one route pair, geometry indices are contiguous (built per part), so the GPU gather is sequential — the indirection's cost is **storage footprint and one extra load per step**, not random access.

Restructuring option (safe, no FFI): replace per-entry routes with a per-route-pair table `{(base: u32, len: u32)}` — 1,263 pairs × 8 B ≈ **10,104 B vs 3,030,740 B (99.7% reduction)**. Cell state becomes route-local: `state = [k_local, t, pair_id, len]`; geometry index = `table[pair_id].base + k_local`. Both CPU (`Segments::index`) and GPU (flow.wgsl) change together; parity enforced by capture test + `assert_parity` (capture.rs:272 → renderer.rs:524, tolerance 0.001).

**Honest limits:** (1) GPU latency improvement is NOT measurable with the current CPU-only Criterion harness — justification must rest on measured memory reduction + parity correctness. (2) This changes the tracer core encoding (f32 state fields, wrap semantics blood.rs / flow.wgsl:26) — **requires human judgment** and full before/after measurement. (3) Alternative lower-risk option: keep routes, only `reserve` the routes vec during construction (allocation reduction without layout change).

### Rebuild-in-render-callback (D-01(c))

Triggers found in `Draw::prepare` (renderer.rs:385):
- **Model::new** (renderer.rs:401) when `(realism, cutaway)` changes → GLB parse (exterior.rs:45 `Glb::from_slice` + JSON deserialize), JPEG decode (exterior.rs:139 `image::load_from_memory_with_format`), texture upload (exterior.rs:157 `q.write_texture`), Geometry buffer init. High realism = 800,000×3 indices (exterior.rs test) ≈ 9.6 MB index buffer — a visible mid-frame hitch.
- **Vessel geometry** (renderer.rs:412 `get_or_insert_with`) → `Mesh::realistic_vessels`/`Mesh::vessels` (mesh.rs:173-184) on first use per detail level; cache reset when High↔non-High realism toggles (renderer.rs:395-397). Bench: mesh_vessels detail=true 27.891 ms; realistic is heavier (ring 40 vs 22 segments, mesh.rs:54-75).

Safe options (all safe Rust):
1. **Memoize parse/decode per static asset** — `parse`/`maps` are deterministic over `&'static [u8]` (exterior.rs:6-7); cache results (e.g. `OnceLock`/map keyed by asset) so rebuilds reuse decoded meshes/textures instead of re-parsing. Pure win, no behavior change; must not break exterior.rs tests (full_detail_asset, cutaway_assets).
2. **Pre-build variants at startup** (Atlas::new, ui/mod.rs:120-150, already before first frame) — removes mid-frame hitches entirely but increases cold start (Android concern). Human judgment.
3. **Background-thread build + swap** (std::thread + Arc/Mutex) — keeps UI responsive; adds synchronization; D-09 warns against unnecessary sync. Human judgment.

Recommendation: option 1 as default (measurable, low-risk); options 2/3 only with human sign-off.

### Duplicated Cell::advance — single source of truth WITHOUT FFI/unsafe (D-01(d))

The advection loop exists twice: Rust `Cell::advance` (blood.rs:169-190, comment "Keep in sync with flow.wgsl") and WGSL `advance` (flow.wgsl:9-30). Shared magic constants duplicated verbatim: stride 137 (blood.rs:61), fill 0.68 (blood.rs:130), golden-ratio 0.618034 (blood.rs:134), transit speeds 38/26 (blood.rs:80-81), radius clamp 0.26/0.055/0.19 (flow.wgsl:29 ≡ blood.rs pos expr), workgroup 64 (flow.wgsl:8).

Safe enforcement options (recommended combination):
1. **Constant-sync test** (new simulation test): parse `app/src/flow.wgsl` as text and assert every shared literal equals the Rust constant. Cheap, safe, test-enforced — directly closes the CONCERNS.md drift risk without GPU.
2. **Cell::advance edge-case unit test** (synthetic `Segments`: gate rate≤0 break, closed-loop wrap `k>=end→first`) — fills the CONCERNS.md test-coverage gap; pure-Rust, no Vulkan.
3. **Capture-test parity gate** — `assert_parity` (renderer.rs:524) + capture.rs:272 already compare GPU vs CPU at 0.001 tolerance; run after every tracer change (D-08).
4. *Heavier option (not default):* build.rs-generated shared constants injected into both Rust and WGSL — safe but adds build complexity; only if human judges drift risk high enough.

**Rule:** any physics-constant change touches blood.rs AND flow.wgsl in the same commit (CONCERNS.md fix approach). No FFI, no unsafe, no shared binary artifact.

### Allocation reduction in hot paths (D-01, MEM-01) — concrete sites

| Site | File:line | Issue | Safe fix |
|------|-----------|------|----------|
| `segments.geometry.push` ×65,245 without reserve | blood.rs:101 | Realloc growth during Blood::new | Pre-pass compute unique-part segment total → `reserve` |
| `segments.routes.extend(range.clone())` ×757,685 | blood.rs:74, :109 | Realloc growth; range clones | Reserve routes capacity (pre-pass over route point sums); or route-table restructuring removes most entries |
| `smooth()` `vec![]` + push without reserve | anatomy/src/lib.rs:223-239 | Realloc per vessel path | Pre-pass sum of `clamp(dist*2.5,5,30)` counts → reserve |
| `tube()` vertices/indices pushes without reserve | anatomy/src/mesh.rs:147, :162 | Realloc in mesh_vessels (27.891 ms bench) | Estimate steps×ring vertices / 6-per-ring-segment indices → reserve |
| `surface()` pushes | anatomy/src/mesh.rs:40, :49 | Heart/cell meshes (startup, one-shot) | Reserve grid-size estimate |
| `Branch.clone()` (out/back Vec<Id>) | anatomy/src/network.rs (supply/drain/pair/fan) | Frequent small vec clones | Marginal; Cow/clone-elision only if measured — low priority |
| exterior `decode()` `.collect()` without reserve | exterior.rs:54-64 | One-shot GLB decode | Reader-provided lengths if available; low priority |

MEM-01 tooling honesty: exact allocation counts require implementing `GlobalAlloc` = `unsafe impl` — **rejected** (Phase 1 D-08, mission rule). Measurable proxies: `Segments::storage_bytes()` (blood.rs:37), VmHWM peak RSS (common.rs), and reserve-driven capacity (fewer reallocs = fewer copy events). Document this limitation in the Phase 2 report.

### Parallelism (D-09)

Current code has **no contention**: single-threaded egui loop (ui/mod.rs `impl eframe::App`), immutable `Arc<Atlas>`/`Arc<Blood>` sharing, dt clamped 0.1 s. Safe parallelism candidates, in expected-value order:
1. **std::thread chunked parallel `Cell::advance`** for the CPU-fallback path — cells are independent, `segments` shared immutable; std-only, zero new deps. Expected gain modest (13,345 cells, ~156 µs/frame single-thread; sync overhead may eat much of it on 12 cores). **Measure first; only keep if benchmark-improved.**
2. **Per-part mesh tube building** — tubes write to a shared `Mesh`, so parallelizing needs per-part local buffers + concat (extra copies); likely net-negative for the 27.9 ms workload. Measure before committing.
3. **Blood::new route loop** — shares dedup state (`ranges`), not parallelizable without restructuring. Skip.

**rayon:** not recommended (dep justification burden, D-06). std::thread scoped is the safe default if parallelism is pursued at all. Human judgment on whether fallback-path parallelism is worth the complexity.## Release Profile (BUILD-01, D-07)

**Current state — verified empirically, not assumed.** `Cargo.toml:15-16` defines only `[profile.dev] debug=0`; there is NO `[profile.release]` override. The actual rustc invocation for a release build (captured via `cargo build -vv` after touching anatomy/src/lib.rs) passes:

```
-C opt-level=3 -C embed-bitcode=no   (no -C codegen-units, no -C lto flag)
```

→ Stock Cargo release defaults confirmed: opt-level=3, LTO off (embed-bitcode=no), codegen-units left at rustc default (16). [VERIFIED: local rustc flag capture; Cargo-book defaults cross-consistent]

**Hidden environment factor (configuration-scope finding):** `~/.cargo/config.toml` (user-global — the repo has NO `.cargo/config.toml`) sets:

```toml
[build]
rustflags = ["-C", "target-cpu=native", "-C", "code-model=small"]
```

These flags apply to EVERY cargo invocation on this machine, including the Phase 1 baseline build. Consequences for Phase 2:
- Before/after comparisons stay valid **only while this config persists** — record it in Phase 2 environment metadata (it is part of the build environment, like rustc version).
- `target-cpu=native` means binaries are tuned to this host CPU — any "binary size/portability" claim must acknowledge this.
- Do not "fix" or remove it as part of optimization (out of scope; it predates Phase 2 and affects baseline comparability).

**Levers to evaluate (measure each, keep only justified):**

| Lever | Expected effect | Measurement | Caveat |
|-------|-----------------|-------------|--------|
| `lto = "thin"` | Cross-crate inlining (blood.rs↔anatomy hot loops); modest build-time cost | clean-build time + 4 bench medians | Baseline binary is GLB-dominated — size delta marginal |
| `lto = true` (fat) | More aggressive optimization; higher build time/RAM | same | wgpu/egui transitive graph (371 lock packages) may inflate build time significantly |
| `codegen-units = 1/2/4` | More optimization per CGU; longer builds | same | Marginal against GLB bulk |
| `opt-level` (keep 3; avoid "s"/"z") | 3 is fastest; s/z shrink code but hurt perf | bench medians | Only regress to s/z if size target outweighs perf — unlikely here |
| `strip = true` | Real binary-size reduction (baseline recorded "not stripped") | binary size | **Changes the meaning of the size metric vs baseline** — human judgment; baseline §6 explicitly recorded strip state |

**Honest reporting rule (D-07):** `include_bytes!` GLB/JPEG assets (~76 MiB of the 79,855,568 B binary, exterior.rs:6-7, :123-134) are data, unaffected by codegen settings. Code-size deltas from LTO/codegen-units will be marginal against asset bulk — state this in every BUILD-01 justification. Clean-build protocol must mirror baseline §6 (`cargo clean` first; local wall time only).

## Dependency Audit (DEP-01, D-06)

All direct dependencies verified in use (grep evidence, HEAD fd6e630):

| Crate | Dep declared in | Use sites | Verdict |
|-------|----------------|-----------|---------|
| gltf 1.4.1 (`utils` only) | app | exterior.rs:45-84 (Glb/Document/reader); `utils = []` empty feature [VERIFIED: registry Cargo.toml] | Keep — already minimal |
| image 0.25.10 (`jpeg` only) | app | exterior.rs:139 | Keep |
| wgpu 24.0.5 (`wgsl` only) | app | renderer.rs, capture.rs, ui/mod.rs; wgsl = naga WGSL frontend for include_str! sources [VERIFIED: registry features] | Keep — backends intentionally minimal |
| eframe 0.31.1 | app | main.rs:35, lib.rs:89 (`run_native`), ui/mod.rs:440 (`impl App`) | Keep |
| glam / bytemuck | anatomy, simulation, app | pervasive (Vec3, Pod structs) | Keep |
| tracing / tracing-subscriber | simulation, app | lib.rs:29-53, sim tick trace | Keep |
| criterion 0.8.2 (dev, cargo_bench_support) | anatomy, simulation | 4 bench targets | Keep — Phase 1 minimal-features precedent |
| pollster / png (dev) | app | capture.rs:20-23, :260-261 | Keep |
| winit / tracing-android (android cfg) | app | lib.rs:52, :64; config.rs:46 | Keep (Android port owned elsewhere) |
| raw-window-handle / objc2-ui-kit (ios cfg) | app | mobile.rs:10, :19 | Keep (iOS port owned elsewhere) |

**Findings:** zero unused direct dependencies. No removal candidates exist. Cargo.lock = 371 packages (transitive chain dominated by wgpu/egui/eframe/gltf-json/serde) — not actionable without breaking functionality. **DEP-01 deliverable = the audit document itself** (this table + justification text), confirming minimization already applied. Any addition (e.g., rayon) requires written justification + `checkpoint:human-verify`.

## Measurement Protocol (D-02) — Phase 2 must mirror Phase 1 exactly

| Aspect | Protocol (from phase1-baseline.md §1-§8) |
|--------|------------------------------------------|
| Criterion config | Defaults: 100 samples, 3 s warm-up, 5 s measurement target |
| Workload constants | 600 frames, dt = 1/60 s (benches/common.rs `PARTICLE_FRAMES`/`TICK_DT` — unchanged) |
| Run mode | Sequential, isolated; NO capture tests during bench runs; no concurrent heavy work |
| Per-task smoke | `cargo bench --workspace --locked --bench <name> -- --sample-size 10` |
| Phase-gate full run | Default-statistics runs for all 4 bench functions; record medians + CIs |
| Throughput | Recompute arithmetically from medians + printed constants (Segment bytes 7,206,420; Cells 13,345) — never invent |
| Peak RSS | VmHWM per bench process (common.rs prints); anatomy figure is combined atlas_build+mesh_vessels peak |
| Build time | `cargo clean` first, then `cargo build --workspace --release --locked` wall time (baseline: 60.55 s) |
| Binary size | `target/release/pulse-atlas` byte count + `file` strip state; interpret vs GLB-dominated ~76 MiB |
| Environment metadata | rustc/cargo version, kernel, cores, RAM, GPU/driver, Vulkan ICD, **plus the global rustflags finding**, git HEAD, Cargo.lock state |
| Capture stdout | Gitignored `target/phase2-capture/`; commit only transcribed numbers (Phase 3 fills the report table) |
| Physiology | `MODEL.md` + `simulation/tests/model.rs` + `simulation/examples/performance.rs` byte-identical (D-03) |
| Safety | `grep -rn 'unsafe' --include='*.rs' app anatomy simulation` → only the two pre-existing sites (see Security Domain) |

Comparability warning: Criterion smoke medians vary run-to-run (Phase 1 VERIFICATION noted blood_init 6.68 ms smoke vs 5.75 ms full). Phase 2 claims must use full statistical runs, not smoke numbers.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Allocation counting | Custom counting GlobalAlloc | VmHWM/statm sampling (common.rs) + storage_bytes | Counting requires `unsafe impl GlobalAlloc` — mission-forbidden; safe procfs sampling already proven |
| GPU/CPU physics equivalence | Shared binary/trait abstraction across Rust↔WGSL | Constant-sync test + capture parity test | WGSL cannot execute without Vulkan; test-enforced equivalence is the safe single-source-of-truth substitute |
| Parallel iteration | rayon | std::thread scoped (only if measured beneficial) | rayon = new dep with justification burden; workload is small |
| Partial buffer updates | Custom dirty-tracking/mapping schemes | Existing `queue.write_buffer` + compute in-place updates | Compute path already avoids per-frame uploads; no new machinery needed |
| Route dedup math | Hand-verified counts | Measured probe (storage_bytes + printed constants) | Baseline discipline: only measured numbers enter the report |

## Anti-Patterns to Avoid

- **Rewriting for sophistication:** D-05 explicitly forbids rewriting because an implementation "looks more sophisticated." Every group needs a measured before/after or a measured memory reduction.
- **Blind LTO enablement:** fat LTO across a 371-package graph may blow build time for marginal runtime gain on a GLB-dominated binary. Measure per lever.
- **GPU latency claims without a GPU bench:** the Criterion harness is CPU-only; do not fabricate GPU-improvement numbers. GPU changes are justified by memory reduction + parity correctness only.
- **Weakening tests:** model assertions (5.04 L/min, 120/80 mmHg), capture parity tolerance 0.001, and all 28 tests stay; new tests only add.
- **Concurrent bench + capture runs:** shared PNG overwrite under target/ + measurement noise (D-08).
- **Touching the global rustflags / iOS unsafe / Android glue:** out of scope; owned by other workflows.## Common Pitfalls

### Pitfall 1: Optimizing the wrong upload path
**What goes wrong:** Treating "full seed upload every frame" as a GPU-path problem when it only exists on the CPU-fallback branch (renderer.rs:449) and reset (renderer.rs:432).
**Why it happens:** CONCERNS.md phrasing conflates paths; `PULSE_CPU=1` / downlevel gating (ui/mod.rs:140-149) selects the fallback silently.
**How to avoid:** State which path each optimization targets; measure the fallback path with the cpu_particles bench + `PULSE_CPU=1` capture runs; don't claim GPU-path upload wins that don't exist.
**Warning signs:** A "per-frame upload" optimization that shows zero change on a compute-capable adapter.

### Pitfall 2: GPU/CPU divergence after tracer changes
**What goes wrong:** Editing blood.rs or flow.wgsl alone → CPU fallback and GPU produce different particle positions in production.
**Why it happens:** Two hand-maintained copies of the same loop; parity only checked under Vulkan (`assert_parity`, capture.rs:272).
**How to avoid:** Change both copies in the same commit; run the new constant-sync test + edge-case unit test (no Vulkan needed) AND the ignored capture test after every tracer change (D-08).
**Warning signs:** Capture test parity failure (>0.001); constants drifting between files.

### Pitfall 3: Non-comparable measurements
**What goes wrong:** Smoke-run medians, concurrent runs, or a different HEAD/env presented as before/after.
**Why it happens:** Criterion smoke variance (6.68 vs 5.75 ms observed in Phase 1); shared PNG/bench interference.
**How to avoid:** Full statistical runs per D-02 protocol; sequential isolation; record HEAD + env metadata incl. global rustflags; transcribe only from captured stdout.
**Warning signs:** Comparing a 10-sample smoke median against a 100-sample baseline median.

### Pitfall 4: GLB-dominated size deltas misread
**What goes wrong:** Claiming "binary shrank by X%" from LTO/strip when ~76 MiB is embedded asset data unaffected by codegen.
**Why it happens:** `include_bytes!` assets dominate the binary (exterior.rs:6-7, :123-134).
**How to avoid:** Report size deltas against the 79,855,568 B baseline with the asset-bulk caveat stated; `strip = true` is the only lever with real size impact but changes metric meaning (human judgment).
**Warning signs:** Size claims without the GLB caveat; strip-state changes unrecorded.

### Pitfall 5: Reserve estimates that under-size
**What goes wrong:** A pre-pass reserve estimate that's too small still triggers reallocs (partial win) or is wrong after geometry filtering (`length < 0.00001` skip at blood.rs:93).
**Why it happens:** Segment counts depend on filtered point counts, not raw point counts.
**How to avoid:** Compute the estimate from the same filtering logic (or reserve generously — over-reserve costs memory, under-reserve costs copies; measure VmHWM impact for MEM-02).
**Warning signs:** Bench latency unchanged after "reserve" commits; VmHWM rise from over-reserve.

### Pitfall 6: Physics-constant edits leaking into model tests
**What goes wrong:** "Optimizing" a physiology constant breaks `simulation/tests/model.rs` assertions (5.04 L/min, 120/80 mmHg) by design.
**Why it happens:** MODEL.md is a contract (D-03); optimizations must not touch formulas.
**How to avoid:** Keep MODEL.md/tests byte-identical; if a constant must change, it's a deliberate justified model change — none planned.
**Warning signs:** Any diff touching simulation/src/lib.rs Params or tests/model.rs.

## Code Examples

### Reserve-driven Blood::new (safe, measured)
```rust
// Source pattern: blood.rs:54-140 (Blood::new). Pre-pass totals, then reserve.
// Estimate geometry segments from unique parts using the SAME filter as the
// build loop (skip length < 0.00001, blood.rs:93):
let est_segments: usize = /* pre-pass over a.parts with identical filter */;
segments.geometry.reserve(est_segments);
// routes total = sum over route occurrences of range lengths; compute in a
// first pass over (systemic, pulmonary) route point sums, then reserve.
```

### Constant-sync test (no Vulkan, no unsafe)
```rust
// Source: new simulation test; literals mirrored from flow.wgsl:8,29 and blood.rs.
#[test]
fn wgsl_matches_rust_constants() {
    let wgsl = include_str!("../../app/src/flow.wgsl");
    assert!(wgsl.contains("clamp(s.start.w*0.26,0.055,0.19)")); // ≡ blood.rs pos expr
    assert!(wgsl.contains("@workgroup_size(64)"));               // ≡ dispatch div_ceil(64), renderer.rs:444
    // plus stride 137 / 0.68 / 0.618034 / 38 / 26 as shared literals
}
```
(Exact literal matching must be written against the actual WGSL text; the test fails loudly on drift.)

### Cell::advance edge-case unit test (synthetic Segments)
```rust
// Source: blood.rs:169-190 semantics; fills CONCERNS.md coverage gap.
// Cases: gate rate <= 0 breaks; wrap k >= end -> first; dt consumed across
// short segments without cutting bends; closed route returns to first.
```

### Route-table restructuring sketch (human-judgment group)
```rust
// Replace Segments.routes (757,685 u32) with per-route-pair table:
struct RouteTable { pairs: Vec<(u32 /*base*/, u32 /*len*/)> } // 1,263 × 8 B ≈ 10 KB
// CPU: Segments::index(i) -> geometry[table[pair_of(i)].base + local(i)]
// GPU: flow.wgsl reads table[pair].base + k_local instead of routes[k]
// Cell state: [k_local, t, pair_id, len] — wrap k>=len -> 0 (flow.wgsl:26)
// Parity: capture test + assert_parity (0.001 tolerance) must pass unchanged.
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Duplicated hand-synced CPU/GPU loops | Test-enforced equivalence (constant-sync + parity capture) | This phase | Drift risk closed without FFI/unsafe |
| Per-entry route indirection (3.03 MB) | Per-route-pair base/len table (~10 KB) | Proposed, measured | 99.7% route-storage reduction; GPU gather loses one indirection load |
| Lazy mid-frame model rebuild | Memoized parse/decode reuse | Proposed | Removes repeated GLB/JPEG work on toggles |
| Stock release profile | Evaluated LTO/codegen-units/strip levers | This phase | Only justified settings kept; GLB caveat stated |

**Deprecated/outdated:** none identified in this domain; wgpu 24 / eframe 0.31 / criterion 0.8 are current locked versions.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Cargo stock release defaults (opt-level=3, codegen-units=16, LTO off) — empirically confirmed via rustc flags (`-C opt-level=3 -C embed-bitcode=no`, no CGU/lto flags); rustc's default codegen-units=16 is training knowledge | Release Profile | LOW — flag absence verified locally; re-verify at execution if uncertain |
| A2 | GPU kernel latency improvements are unmeasurable with the CPU-only Criterion harness | Route indirection / Measurement | MEDIUM — if a GPU bench were added (out of scope), justification basis changes |
| A3 | Exact allocation counts unavailable without unsafe GlobalAlloc | MEM-01 / Don't Hand-Roll | LOW — already decided in Phase 1 (D-08 rejection) |
| A4 | Route-table restructuring preserves GPU/CPU parity at 0.001 tolerance | Route indirection | MEDIUM-HIGH — tracer core encoding change; capture test is the gate; human judgment required |
| A5 | std::thread parallel advance yields net gain on 12 cores for 13,345 cells | Parallelism | MEDIUM — measure first; may be net-negative |
| A6 | Global rustflags (target-cpu=native, code-model=small) persisted through Phase 1 baseline | Measurement / Release Profile | LOW — verified present now; baseline ran on this machine; record and keep stable |

No claim in this research is presented as user-confirmed where it isn't. The former sign-off items are now covered by the locked orchestrator decisions in 02-CONTEXT.md: A4 (route-table parity) is gated by D-11 (PROCEED, gated — capture parity 0.001 + model tests; revert on failure); A5 (parallel gain) is resolved by D-12 (measure-first microbench; adopt only on measured improvement); Q3 memoization is locked by D-13; Q4 strip is locked by D-14. Sign-off is COMPLETE — execution is NOT blocked.

## Open Questions

1. **Is the route-table restructuring worth it given GPU latency is unmeasurable?** — RESOLVED: D-11 (PROCEED, gated: memory-only justification accepted; capture parity 0.001 + model tests gate the change; git revert + documented negative result on any gate failure)
   - What we know: 3,030,740 B → ~10 KB measurable memory reduction; parity gate exists; tracer core encoding changes.
   - What's unclear: whether the planner/user accepts a memory-only justification for a core-physics-adjacent change.
   - Recommendation: human judgment checkpoint before execution; keep the reserve-only fallback as the low-risk alternative.
2. **Should the CPU-fallback path get std::thread parallel advance?** — RESOLVED: D-12 (measure-first microbench; adopt only on measured improvement; otherwise documented negative result; CPU-fallback path only)
   - What we know: cells independent; ~156 µs/frame single-thread; sync overhead uncertain.
   - What's unclear: net gain on 12 cores; complexity vs D-09 "avoid unnecessary synchronization."
   - Recommendation: measure a prototype; keep only if cpu_particles bench improves materially.
3. **Pre-build vs memoize vs background-thread for model rebuilds?** — RESOLVED: D-13 (memoization ONLY; no pre-build, no background thread)
   - What we know: memoize is a pure win; pre-build hurts cold start; background thread adds sync.
   - What's unclear: Android cold-start tolerance (owned by another workflow).
   - Recommendation: memoize by default; ask human before pre-building/background threads.
4. **`strip = true` in release profile?** — RESOLVED: D-14 (strip=true ENABLED; dual stripped/unstripped size reporting vs the not-stripped baseline)
   - What we know: real size reduction; baseline recorded "not stripped."
   - What's unclear: whether mission wants stripped binaries comparable to baseline.
   - Recommendation: human judgment; if adopted, record strip-state change explicitly.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo | All gates, benches, builds | ✓ | 1.99.1 (both) | — |
| Vulkan ICD | Capture tests (GPU-vs-CPU parity) | ✓ `/usr/share/vulkan/icd.d/nvidia_icd.json` (RTX 3060, GA106) | driver 620.85.02 | CPU fallback path (`PULSE_CPU=1`) for non-GPU checks |
| git | Commit discipline, HEAD recording | ✓ | repo clean at fd6e630 | — |
| criterion 0.8.2 | Bench harness | ✓ (Cargo.lock) | 0.8.2 | — |
| 12 cores / 31 GiB RAM | Bench + clean-build measurement | ✓ | per baseline §1 | — |
| Global rustflags config | Build comparability | ✓ `~/.cargo/config.toml` | target-cpu=native, code-model=small | Record in env metadata; do not alter |

**Missing dependencies with no fallback:** none — execution is unblocked.
**Missing dependencies with fallback:** none needed.

## Validation Architecture

> nyquist_validation is enabled in `.planning/config.json` (no explicit false).

### Test Framework
| Property | Value |
|----------|-------|
| Framework | cargo test (built-in) + criterion 0.8.2 (`cargo_bench_support`) |
| Config file | none — Cargo-native; benches declared in anatomy/simulation Cargo.toml |
| Quick run command | `cargo test --locked --workspace` (28 passed / 1 ignored baseline) |
| Full suite command | `cargo test --locked --workspace` + `cargo bench --workspace --locked` (full statistical) + gates |
| Capture (parity) command | `cargo test --locked capture -- --ignored` (+ `SMALL=1 PULSE_CPU=1` variant) — sequential, after physics/render changes |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| PERF-02 | Hot-path latency improved, no regressions | bench comparison + regression suite | `cargo bench --workspace --locked` (full) vs baseline medians; `cargo test --locked --workspace` | ✅ harness exists; comparison = new Phase 2 record |
| MEM-01 | Allocation/copy reduction measured | bench + storage_bytes + VmHWM | bench stdout (`Segment bytes`, `Cells`, `Peak RSS`) — exact alloc counts NOT toolable safely (A3) | ✅ helpers exist; limitation documented |
| MEM-02 | Peak RSS reduced where justified | bench VmHWM | bench stdout `Peak RSS (VmHWM):` lines vs 19,848/24,488/74,908 kB | ✅ |
| DEP-01 | Audit complete, justified | static audit | grep usage per dep (table above) + written justification doc | ✅ evidence collected; doc = Phase 2 deliverable |
| BUILD-01 | Profile tuning measured | clean-build time + binary size | `cargo clean && cargo build --workspace --release --locked` wall time; `stat`/`file` on binary | ✅ protocol mirrors baseline §6 |
| SAFETY-01 | No new unsafe | static grep gate | `grep -rn 'unsafe' --include='*.rs' app anatomy simulation` → only mobile.rs:19 + lib.rs:63 | ✅ |
| VER-01 | Gates green per group | fmt/clippy/test | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo test --locked --workspace` | ✅ |

### Sampling Rate
- **Per task commit:** quick gates (`fmt`/`clippy`/`test`) + smoke bench `--sample-size 10` for touched paths.
- **Per wave merge:** full statistical bench runs (sequential) + full test suite.
- **Phase gate:** full suite green + full bench comparison recorded + capture tests run sequentially after physics/render groups (D-08).

### Wave 0 Gaps
- [ ] NEW test: `simulation/tests` constant-sync test (wgsl ↔ Rust literals) — addition, not a gap in existing infra.
- [ ] NEW test: `Cell::advance` edge-case unit test (synthetic Segments) — addition.
- [ ] Framework: none missing — cargo test + criterion already wired (Phase 1).
- Capture harness exists (`app/src/capture.rs`, `#[ignore]`) — run at phase gate, not Wave 0.

## Security Domain

> `security_enforcement` enabled, ASVS level 1 (config). This is an offline educational simulator with no network, no auth, no secrets.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | N/A — offline, no users |
| V3 Session Management | no | N/A |
| V4 Access Control | no | N/A |
| V5 Input Validation | marginal | Config/preference file parsing (locale.rs/theme.rs/preferences.rs) already handles failures via `save_failed` flag + warning log (CONCERNS.md) — unchanged this phase |
| V6 Cryptography | no | N/A — no crypto in scope |

### Known Threat Patterns
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Unsafe code introduction during optimization | Tampering | SAFETY-01 grep gate after every group (D-04); zero new unsafe/FFI/asm |
| Embedded-asset panic mid-frame (GLB unwrap chain) | Denial of service | Pre-existing; Phase 2 memoization must not change unwrap behavior; validate at startup only if human-approved |
| Measurement tampering (invented numbers) | Repudiation | D-02: only transcribed stdout numbers; throughput recomputable from printed constants |

**Pre-existing unsafe sites (documented, NOT to be touched or extended):**
- `app/src/ui/mobile.rs:19` — iOS `UIView` cast, `cfg(target_os="ios")`-guarded, with SAFETY comment.
- `app/src/lib.rs:63` — `#[unsafe(no_mangle)] android_main` (NativeActivity ABI attribute, not an unsafe block).

The SAFETY-01 gate must whitelist exactly these two and assert no additional occurrences. Mission rule: no unsafe introduced anywhere in changed code.

## Sources

### Primary (HIGH confidence — verified this session)
- Local code read: `app/src/renderer.rs` (Draw::prepare :385-452, assert_parity :524), `app/src/flow.wgsl` (:8-30), `simulation/src/blood.rs` (:31-190), `anatomy/src/mesh.rs` (:21-184), `anatomy/src/lib.rs` (:223-239), `anatomy/src/network.rs`, `anatomy/src/graph.rs`, `app/src/exterior.rs`, `app/src/ui/mod.rs` (:120-158), `app/src/capture.rs`, `simulation/src/lib.rs`, all Cargo.tomls.
- Local measurement probe (temporary example, deleted, repo clean): parts 3,999 / geometry 65,245 (4,175,680 B) / routes 757,685 (3,030,740 B) / seeds 13,345 (640,560 B) / storage 7,206,420 B — matches baseline printed constant.
- rustc flag capture (`cargo build -vv`): release = opt-level=3, embed-bitcode=no, no CGU/lto flags; global `~/.cargo/config.toml` rustflags (target-cpu=native, code-model=small).
- Registry-cache feature inspection: gltf-1.4.1 (`utils = []`), wgpu-24.0.5 (`wgsl` = naga frontend).
- Baseline artifacts: `.planning/baselines/phase1-baseline.md`, `01-VERIFICATION.md`, `CONCERNS.md`.

### Secondary (MEDIUM confidence)
- Cargo profile defaults table (Cargo book) — cross-consistent with local flag capture; web search unavailable (HTTP 402) this session.
- `cargo search rayon` → rayon 1.12.0 exists on crates.io (registry verification; not recommended by default).

### Tertiary (LOW confidence — flagged for validation)
- rustc default codegen-units = 16 when flag absent (training knowledge; verify at execution if needed).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — all deps verified in-use with grep + registry feature inspection.
- Architecture/hotspot analysis: HIGH — code read with line refs + locally measured data shapes matching the baseline constant.
- Pitfalls: HIGH — derived from observed code paths + Phase 1 verification notes.
- Route-table restructuring payoff: MEDIUM — memory reduction is arithmetic-certainty; GPU latency unmeasurable (A2); parity risk flagged (A4).
- Release-profile outcomes: MEDIUM — levers identified, effects require per-lever measurement.

**Research date:** 2026-12-16
**Valid until:** ~2027-01-15 (30 days; stable codebase, but re-verify HEAD/env before execution)

**Human-judgment items requiring sign-off before execution:**
1. Route-table restructuring (tracer core encoding change) — Open Question 1.
2. CPU-fallback std::thread parallel advance — Open Question 2.
3. Model rebuild strategy beyond memoization (pre-build / background thread) — Open Question 3.
4. `strip = true` release setting — Open Question 4.
5. Any dependency addition (rayon or otherwise) — D-06 justification + checkpoint.