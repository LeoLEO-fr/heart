# Codebase Concerns

**Analysis Date:** 2026-12-16

## Tech Debt

**Particle tracer: duplicated CPU/GPU implementation of `Cell::advance`:**
- Issue: The advection loop exists twice — in Rust (`simulation/src/blood.rs`, `Cell::advance`) and in WGSL (`app/src/flow.wgsl`, `advance` compute entry). The code carries an explicit "Keep in sync with flow.wgsl" comment; there is no automated enforcement outside the GPU-parity assertions in `app/src/renderer.rs` (`Gpu::assert_parity`), which run only under `cfg(test)` and only when compute is available.
- Files: `simulation/src/blood.rs` (~lines 150–190), `app/src/flow.wgsl`, `app/src/renderer.rs`
- Impact: Any physics tuning made in one copy silently diverges from the other; the CPU fallback and GPU paths would produce different particle positions in production.
- Fix approach: Treat the two implementations as a single logical unit — change both in the same commit; extend `assert_parity` into a runnable parity test (it currently requires Vulkan). Never add a flow parameter to only one copy.

**CPU particle fallback uploads the entire seed buffer every frame:**
- Issue: When compute is unavailable (`Gpu::compute.is_none()`), `Draw::prepare` advances every cell on the CPU (`g.fallback`) and then does `q.write_buffer(&g.instances, 0, bytemuck::cast_slice(&g.fallback))` — a full CPU→GPU copy of all seeds each frame.
- Files: `app/src/renderer.rs` (`Draw::prepare`), `simulation/src/blood.rs`
- Impact: Per-frame bandwidth-heavy upload of `seeds.len() * 48` bytes plus an O(cells × segments-crossed) CPU loop. Scales linearly with particle count.
- Fix approach: Primary optimization target. Options: ping-pong GPU buffers (compute path only), throttle uploads, or port the tracer fully to compute and drop the CPU path on capable adapters.

**GPU tracer indirection through `routes`:**
- Issue: The WGSL compute loop reads `segments[routes[k]]` — a two-level indirection per segment step. Route arrays duplicate shared vessel geometry indices across routes (`segments.routes.extend(range.clone())` in `Blood::new`).
- Files: `simulation/src/blood.rs` (`Blood::new`, `Segments::index`), `app/src/flow.wgsl`
- Impact: Random-ish gather traffic across the segments buffer; route duplication inflates the routes vec (each vessel appears in both systemic and pulmonary routes, sometimes multiple times).
- Fix approach: Measure whether pre-resolving routes into per-cell segment tables improves cache behavior; verify with `simulation/examples/performance.rs` and the capture GPU-vs-CPU comparison.

**Model rebuilds happen inside the render callback:**
- Issue: `Draw::prepare` constructs `Model::new` (GLB parse + texture upload via `app/src/exterior.rs`) and vessel geometry (`Mesh::realistic_vessels` / `Mesh::vessels`) on first use or whenever realism/cutaway/detail changes — on the frame thread.
- Files: `app/src/renderer.rs` (`Draw::prepare`, `Model::new`, `vessels` cache), `app/src/exterior.rs`
- Impact: Visible frame hitch when toggling graphics quality, cutaway, or vessel detail level.
- Fix approach: Pre-build geometry variants at startup or on a background thread; document the current lazy caching (`vessels: [Option<Geometry>; 2]`) as intentional.

**`Blood::new` is O(parts × routes × points) at startup with repeated clones:**
- Issue: Route construction clones ranges and re-walks shared vessel point lists per route occurrence; seed placement runs an inner linear scan per cell.
- Files: `simulation/src/blood.rs` (`Blood::new`), measured by `simulation/examples/performance.rs`
- Impact: Startup latency only (no per-frame cost); matters for Android cold start. Baseline median is printed by the performance example.
- Fix approach: Measure before optimizing; startup cost is bounded and one-shot.

**Heavy `unwrap()` use in atlas graph navigation:**
- Issue: `anatomy/src/network.rs`, `anatomy/src/network/head.rs`, `anatomy/src/network/thorax.rs` chain `points.last().unwrap()` / `out.last().unwrap()` when walking vessel links; `anatomy/src/terms.rs` unwraps CSV field reads.
- Files: `anatomy/src/network.rs`, `anatomy/src/network/head.rs`, `anatomy/src/network/thorax.rs`, `anatomy/src/terms.rs`
- Impact: A malformed atlas definition panics at build time rather than producing a diagnostic.
- Fix approach: Low priority (data is procedural and committed); prefer `expect` with a named invariant when touching these files.

**Embedded GLB loading is a chain of `unwrap()`/`expect`:**
- Issue: `app/src/exterior.rs` unwraps the embedded heart GLB (json, bin, normals, tex coords, indices, 3 textures).
- Files: `app/src/exterior.rs`
- Impact: If the shipped asset ever changes shape, the app panics at Model build time (possibly inside `Draw::prepare`, i.e. mid-frame).
- Fix approach: Validate at startup; keep asset regeneration behind the documented Blender pipeline.

## Known Bugs

**No TODO/FIXME/HACK markers exist anywhere in the source.** The only acknowledged bug class is Android background-resume dt spikes, already mitigated: `app/src/ui/mod.rs` clamps `dt` to 0.1 s (comment cites the lifecycle resume bug class) and `Sim::tick` in `simulation/src/lib.rs` re-clamps. Keep both clamps when changing the sim clock.

**Guide cells are precomputed only once:**
- Symptoms: `guides[id]` in `simulation/src/blood.rs` (`Blood::new`) is computed against `[0.; 4]` flow at construction; `Atlas::render` in `app/src/ui/mod.rs` only advances `self.guide` (seed 0) each frame. Guide positions therefore reflect construction-time flow, not live sim state.
- Trigger: Query `guide_at(id)` after changing parameters.
- Workaround: Use `blood.seeds[0]` / the live `guide` for anything time-dependent.

## Security Considerations

**Local preference/config writes:**
- Risk: `app/src/locale.rs`, `app/src/theme.rs`, `app/src/realism.rs`, `app/src/preferences.rs` write `config.json` / preference files. Failures are surfaced via the `save_failed` flag and a warning log in `app/src/ui/mod.rs` rather than panics — acceptable.
- Current mitigation: Offline app, no network I/O, no secrets; embedded assets only.
- Recommendations: None needed. One unsafe block exists (`app/src/ui/mobile.rs`, iOS `UIView` cast) — iOS-only, `cfg`-guarded; do not extend it to other platforms without review. `#[unsafe(no_mangle)] android_main` in `app/src/lib.rs` is the standard NativeActivity ABI and is safe as-is.

## Performance Bottlenecks

**CPU fallback path (worst offender):**
- Problem: Every-frame CPU advance of all cells plus a full storage-buffer write-back.
- Files: `app/src/renderer.rs` (`Draw::prepare` else-branch), `simulation/src/blood.rs` (`Cell::advance`)
- Cause: No compute shader available (downlevel adapter, buffer-size limit, or `PULSE_CPU=1` / the `cpu_particles` flag in `app/src/ui/mod.rs` `Atlas::new`).
- Improvement path: The GPU compute path (`app/src/flow.wgsl`, workgroups of 64) already dispatches `seeds.len().div_ceil(64)` workgroups per frame with zero CPU work. Optimize either (a) the CPU loop's inner segment-walk, or (b) the GPU kernel's route indirection; measure with `simulation/examples/performance.rs` and the `app/src/capture.rs` GPU-vs-CPU hash comparison.

**Per-frame buffer writes:**
- Problem: `q.write_buffer(&g.frame, ...)` (tiny uniform) plus, in Microscopy mode, a rewrite of `micro_instances` (132 CPU-computed cells via `micro_instance`) every frame; on reset the full seeds buffer is re-uploaded.
- Files: `app/src/renderer.rs` (`Draw::prepare` reset branch, `micro_instances`)
- Cause: Microscopy positions are procedural, not simulated on CPU.
- Improvement path: Microscopy rewrite is 132 × 48 B — negligible; reset upload is one-shot. Low priority.

**Startup cost:**
- Problem: `Atlas::build()` + `Blood::new()` run before the first frame (`app/src/ui/mod.rs` `Atlas::new`).
- Files: `anatomy/src/lib.rs`, `simulation/src/blood.rs`
- Cause: Procedural mesh/graph generation.
- Improvement path: `simulation/examples/performance.rs` prints the median init time and segment bytes as a reproducible baseline — use it as the before/after metric for any optimization work.

## Fragile Areas

**`simulation/src/blood.rs` seed/route construction magic numbers:**
- Files: `simulation/src/blood.rs` (`Blood::new`, `Cell::advance`)
- Why fragile: Stride 137 (prime, with a fallback if `a.pulmonary.len()` is a multiple of 137), golden-ratio offset 0.618034, fill factor 0.68, transit speeds 38/26, and the cell radius expression `(s.start[3] * 0.26).clamp(0.055, 0.19)` — duplicated verbatim in `app/src/flow.wgsl`. Changing atlas sizes or these constants silently changes particle distribution and the GPU/CPU parity tolerances.
- Safe modification: Change constants in both Rust and WGSL together; rerun `cargo test --locked --workspace` and the ignored capture tests.

**`simulation/tests/model.rs` hardcoded physiology expectations:**
- Files: `simulation/tests/model.rs`, `MODEL.md`
- Why fragile: Tests assert exact values (5.04 L/min output, 120/80 mmHg references). Any formula change in `Params` (`simulation/src/lib.rs`) breaks them by design — intentional regression protection.
- Safe modification: Update `MODEL.md` and the assertions in the same change.

**`app/src/renderer.rs` pipeline entry-point string matching:**
- Files: `app/src/renderer.rs` (`pipeline`: `"sky"`, `"cell"`, `"wall_depth"` special-cased)
- Why fragile: Behavior is keyed on shader entry-point names; renaming a WGSL function in `app/src/scene.wgsl` or `app/src/flow.wgsl` breaks pipeline construction at runtime. Shaders are concatenated with `frame.wgsl` as a shared prelude for both scene and flow modules.
- Safe modification: Rename WGSL entries and the Rust match arms together.

**Android port in flight:**
- Files: `app/src/lib.rs` (`android_main`), `packaging/android/` (Gradle project; `app/build/` outputs and 72 MB × 2 `jniLibs/*.so` exist but are untracked — covered by `packaging/android/.gitignore`)
- Why fragile: The Android path reuses the desktop lib with winit glue pinning and Vulkan-only backend; the `PULSE_CPU` / capture-test env matrix applies there. Keep `--locked` and the AGENTS.md verification gates.

## Scaling Limits

**Particle count:**
- Current capacity: `seeds.len()` derived from route duration × 0.68 per route pair; total bytes via `Segments::storage_bytes()`.
- Limit: The compute path is gated by `max_storage_buffer_binding_size` and `max_storage_buffers_per_shader_stage >= 3` (`app/src/ui/mod.rs` `Atlas::new`); exceeding either silently falls back to CPU.
- Scaling path: Route geometry deduplication (share segments across routes without the `routes` indirection) or chunked storage buffers.

**Sim loop:** Single-threaded egui `update` loop (`app/src/ui/mod.rs` `impl eframe::App`); `dt` clamped to 0.1 s; paused state throttles repaint to 150 ms. Concurrency is limited to `Arc<Atlas>` / `Arc<Blood>` immutable data shared between UI and the GPU callback — no mutable shared state.

## Dependencies at Risk

**winit / android-activity glue version coupling:**
- Risk: `app/src/lib.rs` notes the NativeActivity glue version must match winit's pinned re-export; bumping winit can break the Android entry.
- Impact: Android build only.
- Migration plan: Keep Cargo.lock committed (`--locked` everywhere); bump deliberately and run the Android packaging flow.

**gltf / embedded GLB asset pipeline:**
- Risk: `app/src/exterior.rs` depends on the embedded Grab3D GLB keeping its exact structure (single mesh, single primitive, tex coord set 0, PBR textures).
- Impact: Heart rendering panics if the asset is regenerated differently.
- Migration plan: Documented Blender export notes in README.md; validate assumptions at load time before adding new asset variants.

## Missing Critical Features

**No benchmarks in CI:** performance is measured only manually via `simulation/examples/performance.rs` and the ignored capture tests. An optimization mission needs a repeatable harness — consider wrapping the performance example as a regression-checked benchmark.

**No parity gate for CPU/GPU tracer in normal CI:** `Gpu::assert_parity` and the capture GPU-vs-CPU comparison require a Vulkan driver (`cargo test --locked capture -- --ignored`). On build machines without Vulkan, CPU/GPU divergence would go unnoticed.

## Test Coverage Gaps

**Capture/render tests:**
- What's not tested: Actual rendering output, shader compilation, compute correctness — all capture tests are `#[ignore]` ("needs a Vulkan ICD").
- Files: `app/src/capture.rs`
- Risk: Shader or pipeline changes ship unverified on driver-less machines.
- Priority: Medium (mitigated locally by running `cargo test --locked capture -- --ignored`).

**CPU particle advance edge cases:**
- What's not tested: `Cell::advance` behavior at gate boundaries (rate ≤ 0 break, closed-loop wrap `k >= end → first`) has no unit test; only end-to-end model assertions exist.
- Files: `simulation/src/blood.rs`, `simulation/tests/model.rs`
- Risk: Valve-gate flow changes break particle stalling unnoticed.
- Priority: Medium — a small unit test with synthetic `Segments` would pin this.

**UI layout logic:**
- What's not tested: `app/src/ui/mobile.rs` compact-layout thresholds and `app/src/ui/panels.rs` widget logic are exercised only through capture screenshots.
- Files: `app/src/ui/mobile.rs`, `app/src/ui/panels.rs`
- Risk: Layout regressions surface only visually.
- Priority: Low.

---

*Concerns audit: 2026-12-16*