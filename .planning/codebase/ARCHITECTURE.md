<!-- refreshed: 2026-12-16 -->
# Architecture

**Analysis Date:** 2026-12-16

## System Overview

```text
┌──────────────────────────────────────────────────────────────────────┐
│                        app (pulse-atlas)                             │
│  window · renderer · shaders · egui UI                               │
│  `app/src/main.rs` (desktop) · `app/src/lib.rs` (Android cdylib)     │
│  `app/src/ui/` panels+viewport · `app/src/renderer.rs` GPU layer     │
└───────────────┬──────────────────────────────────┬───────────────────┘
                │                                  │
                ▼                                  ▼
┌───────────────────────────────┐  ┌───────────────────────────────────┐
│          simulation           │  │              anatomy              │
│ cardiac timing · pressure ·   │  │ procedural structures · mesh ·    │
│ flow · ECG · blood particles  │  │ vessel graph · terminology        │
│ `simulation/src/`             │  │ `anatomy/src/`                    │
└───────────────┬───────────────┘  └───────────────┬───────────────────┘
                │   (simulation → anatomy)         │
                ▼                                  ▼
┌──────────────────────────────────────────────────────────────────────┐
│  Anatomy atlas (data)                                                │
│  `Atlas { parts, links, systemic, pulmonary }` — `anatomy/src/lib.rs`│
└──────────────────────────────────────────────────────────────────────┘
```

## Component Responsibilities

| Component | Responsibility | File |
|-----------|----------------|------|
| Anatomy atlas | Builds the 3D vessel graph: chambers, valves, arteries, veins, beds; graph edges; i18n terms | `anatomy/src/lib.rs`, `anatomy/src/graph.rs` |
| Vessel network | Region-by-region procedural vessel placement (head, thorax, limbs, abdomen) | `anatomy/src/network.rs`, `anatomy/src/network/head.rs`, `anatomy/src/network/thorax.rs`, `anatomy/src/network/limbs.rs`, `anatomy/src/network/abdomen.rs` |
| Mesh tessellator | Parametric surface/tube generation; sews vessel rims at junctions | `anatomy/src/mesh.rs`, `anatomy/src/mesh/junction.rs` |
| Terminology | English/Latin/Russian/Greek vessel names from embedded TSV | `anatomy/src/terms.rs`, `anatomy/src/vessels.tsv` |
| Cardiac model | Params (HR, SV, diameter), beat phase, pressure derivation | `simulation/src/lib.rs`, `simulation/src/heart.rs` |
| Blood transport | Per-vessel speed profiles, GPU-compatible Segment/Cell/Segments/Blood | `simulation/src/blood.rs` |
| ECG | Lead-II-like dimensionless trace + 250 Hz sample history | `simulation/src/ecg.rs` |
| App state | `ui::Atlas` — mode, selection, camera, sim instance, directory | `app/src/ui/mod.rs` |
| Renderer | wgpu pipelines, uniform `Frame`, compute shader for particle advance | `app/src/renderer.rs`, `app/src/frame.wgsl`, `app/src/scene.wgsl`, `app/src/flow.wgsl` |
| Camera | Pose → view/projection matrices, picking via landmarks | `app/src/camera.rs`, `app/src/exterior.rs` |
| Config/prefs | Platform-abstracted startup config + persisted preferences | `app/src/config.rs`, `app/src/preferences.rs` |
| Locale/theme | Runtime language and palette selection (atomic globals) | `app/src/locale.rs`, `app/src/greek.rs`, `app/src/theme.rs` |
| UI layout | Desktop nav/panels, compact/mobile layout, directory search, widgets | `app/src/ui/panels.rs`, `app/src/ui/viewport.rs`, `app/src/ui/mobile.rs`, `app/src/ui/directory.rs`, `app/src/ui/widgets.rs` |

## Pattern Overview

**Overall:** Layered data-driven simulation; procedural generation with embedded assets

**Key Characteristics:**
- Strict crate layering: `simulation` depends on `anatomy`; `app` depends on both. No reverse dependencies.
- All geometry and data is generated at runtime (no runtime asset files); shaders, fonts, and GLB models ship in the binary via `include_str!`/`include_bytes!`.
- Single GPU-compatible data layout: `bytemuck::Pod` structs (`anatomy::Vertex`, `simulation::Segment`/`Cell`, `app::renderer::Frame`) are shared verbatim between CPU and WGSL shaders.
- Same code compiles for desktop (bin `pulse-atlas`) and Android (cdylib `libpulse_atlas.so`); platform differences isolated behind `#[cfg(target_os = "android")]` and `[target.'cfg(...)']` dependency blocks in `app/Cargo.toml`.
- Physiology is a documented contract: `MODEL.md` formulas and hardcoded assertions in `simulation/tests/model.rs` (5.04 L/min output, 120/80 mmHg).

## Layers

**Anatomy (data layer):**
- Purpose: Procedural cardiovascular atlas — positions, radii, vessel centerlines, graph connectivity, oxygen content, i18n terms.
- Location: `anatomy/src/`
- Contains: `Atlas`, `Part`, `Kind`, `Id` (usize type alias), `Connections`, `Mesh`/`Vertex`, region network builders.
- Depends on: glam, bytemuck only. No simulation or app code.
- Used by: `simulation` and `app`.

**Simulation (physics layer):**
- Purpose: Cardiac timing, pressure/flow math, ECG, blood cell transport (CPU + GPU-compatible state).
- Location: `simulation/src/`
- Contains: `Params`, `Sim`, `Beat`, `History`, `ecg()`, `Blood`, `Segments`, `Segment`, `Cell`.
- Depends on: `anatomy` (for `Part`, `Atlas`), tracing.
- Used by: `app`.

**App (presentation layer):**
- Purpose: eframe window, egui UI, wgpu rendering, camera, platform config, capture tests.
- Location: `app/src/`
- Contains: `ui::Atlas` (app state), `renderer::Gpu`/`Draw`/`Frame`, camera, locale/theme/preferences/config, shaders.
- Depends on: both crates, eframe, wgpu, image, gltf.
- Used by: desktop `main.rs`, Android `android_main`, capture tests.

## Data Flow

### Primary Frame Path

1. `eframe::run_native` drives `ui::Atlas::update` (`app/src/ui/mod.rs:441`) every frame.
2. `Sim::tick(elapsed)` (`simulation/src/lib.rs`) advances beat phase and travel; returns `[travel, pulse, ejection, filling]`.
3. UI reads sim state, builds `renderer::Frame` uniforms (`app/src/renderer.rs:13`) and calls `Atlas::render` (`app/src/ui/mod.rs:283`).
4. Scene pass: `renderer::Gpu` draws organ/vessel meshes and blood cells via `scene.wgsl`; compute pass: `flow.wgsl` `advance` workgroup integrates `Cell` positions along `Segments` when GPU particles enabled (else CPU `Blood::advance`, `simulation/src/blood.rs:169`).

### Atlas Build Flow (startup)

1. `Atlas::build()` (`anatomy/src/lib.rs`) constructs `parts` and `systemic`/`pulmonary` routes.
2. `index_routes()` (`anatomy/src/graph.rs`) wires upstream/downstream edges, territory supply, and ordinal disambiguation.
3. `Mesh::vessels` / `Mesh::realistic_vessels` + `mesh::junction::sew` tessellate tubes and stitch junctions into shared moving vertices.
4. `Blood::new(&Atlas)` (`simulation/src/blood.rs:54`) derives per-vessel speed/transport profile into `Segments`.

**State Management:**
- Per-frame state lives in `ui::Atlas` fields (`app/src/ui/mod.rs:91`): mode, selected part id, camera pose, sim, circuit/isolate filters.
- Cross-cutting singletons: `locale::LANGUAGE` and `theme::THEME` are `AtomicU8` statics (`app/src/locale.rs`, `app/src/theme.rs`); `anatomy::terms::TERMS` is a `LazyLock<HashMap>` (`anatomy/src/terms.rs`).
- Preferences persist to an OS config directory via `preferences::save/load` (`app/src/preferences.rs`); tests redirect to a temp dir.

## Key Abstractions

**`Id = usize` part identifier:**
- Purpose: Index into `Atlas::parts`; fixed constants `RA=0, RV=1, LA=2, LV=3, TRICUSPID=4, MITRAL=5, PULMONIC=6, AORTIC=7, RIGHT_LUNG=8, LEFT_LUNG=9, AORTA=11` in `anatomy/src/lib.rs`.
- Pattern: Numeric handles never appear as anatomical names in logic; names only for display via `Atlas::label` (`anatomy/src/graph.rs`).

**`Connections` (vessel graph edges):**
- Purpose: Directed upstream/downstream adjacency + supplying artery `territory` + `ordinal`.
- Examples: built in `anatomy/src/graph.rs`, consumed by junction sewing (`anatomy/src/mesh/junction.rs`) and UI directory (`app/src/ui/directory.rs`).

**`Pod` struct parity (CPU ↔ WGSL):**
- Purpose: Identical memory layouts across Rust and shaders.
- Examples: `anatomy::Vertex` (`anatomy/src/mesh.rs:7`), `simulation::Segment`/`Cell` (`simulation/src/blood.rs`), `app::renderer::Frame` (`app/src/renderer.rs:13`) mirrored by matching structs in `app/src/frame.wgsl` and `app/src/flow.wgsl`.

**`Realism` levels:**
- Purpose: Selects tessellation detail (Low/Medium/High) in mesh generation and particle counts.
- Examples: `app/src/realism.rs`; branching in `anatomy/src/mesh.rs` `tube()`.

## Entry Points

**Desktop binary:**
- Location: `app/src/main.rs`
- Triggers: `cargo run` (default member `app`).
- Responsibilities: `AppConfig::from_desktop` (argv `--verbose`/`--en`/`--el`, env `PULSE_CPU`), logging init, Metal (Apple) / Vulkan backend selection, eframe run with `ui::Atlas::new`.

**Android entry:**
- Location: `app/src/lib.rs` `#[unsafe(no_mangle)] fn android_main`
- Triggers: NativeActivity via winit re-export of android-activity 0.6.
- Responsibilities: `AppConfig::from_android` (bundled `assets/config.json`), Vulkan via system libvulkan.so, tracing-android logcat layer.

**Capture tests:**
- Location: `app/src/capture.rs`
- Triggers: `cargo test --locked capture -- --ignored` (needs Vulkan ICD; env knobs SMALL, PULSE_CPU, PULSE_THEME, PULSE_PHONE, PULSE_TEST_GREEK).
- Responsibilities: Offscreen render through the real egui callback, GPU-vs-CPU particle parity (`renderer::Gpu::assert_parity`, `app/src/renderer.rs:524`).

**Export examples:**
- `anatomy/examples/export.rs` (one-way OBJ export to `target/atlas/` for Blender), `anatomy/examples/catalog.rs` (atlas dump), `simulation/examples/performance.rs`.

## Architectural Constraints

- **Threading:** Single-threaded event loop (eframe/winit). GPU work is async via wgpu queues; `pollster::block_on` only in capture tests. No worker threads in crate code.
- **Global state:** `LANGUAGE` / `THEME` `AtomicU8` statics (`app/src/locale.rs`, `app/src/theme.rs`) set once at startup, mutable at runtime via UI select; `TERMS` `LazyLock` in `anatomy/src/terms.rs`.
- **Circular imports:** None. Crate DAG is strictly anatomy → simulation → app.
- **Shader coupling:** `app/src/renderer.rs` concatenates `frame.wgsl` as prelude before **both** `scene.wgsl` and `flow.wgsl` (`app/src/renderer.rs:260,282`). Anything declared in `frame.wgsl` is available in both passes — do not duplicate it there.
- **Platform cfg split:** Android/iOS behavior lives behind `#[cfg(target_os)]` and `[target.'cfg(...)']` blocks in `app/Cargo.toml`; desktop paths must stay untouched by Android changes.
- **Edition 2024, resolver 3, committed Cargo.lock:** Always build with `--locked`; `default-members = ["app"]` means verification needs `--workspace`.
- **Physiology contract:** Formulas in `MODEL.md` are fixed; `simulation/tests/model.rs` asserts specific outputs (5.04 L/min, 120/80 mmHg). Changing physiology breaks these assertions by design.

## Anti-Patterns

### Duplicating shader declarations

**What happens:** Declaring `Frame` or helper structs inside `scene.wgsl` or `flow.wgsl`.
**Why it's wrong:** `frame.wgsl` is already concatenated before both shaders (`app/src/renderer.rs:260,282`); duplication causes compile errors or silent divergence between passes.
**Do this instead:** Put shared declarations in `app/src/frame.wgsl`; keep pass-specific code in the pass file.

### Using anatomical names as logic keys

**What happens:** Matching on `part.name` strings for graph logic.
**Why it's wrong:** Names are localized (ru/en/el) and carry ordinal suffixes; logic must use `Id` and `Kind`.
**Do this instead:** Use `anatomy::Id` constants and `Kind` (`anatomy/src/lib.rs`); names only for display via `label`/`tr`.

### Drifting CPU/GPU data layouts

**What happens:** Changing a `Pod` struct in Rust without updating the matching WGSL struct.
**Why it's wrong:** `Cell`/`Segment` must be byte-identical for the compute shader and CPU fallback to agree; capture tests compare them.
**Do this instead:** Edit `simulation/src/blood.rs` structs and `app/src/flow.wgsl` together; run `cargo test --locked capture -- --ignored`.

### Implicit physiology edits

**What happens:** Tweaking constants in `simulation/src/lib.rs` without checking `MODEL.md`.
**Why it's wrong:** `simulation/tests/model.rs` asserts specific outputs; unreviewed changes break the documented contract.
**Do this instead:** Change `MODEL.md` first, then code, then update assertions in `simulation/tests/model.rs`.

## Error Handling

**Strategy:** Fail-fast with `assert!`/`unwrap!`/`expect!` at construction boundaries; graceful degradation for IO.

**Patterns:**
- Construction asserts: `anatomy/src/network.rs` `path()` asserts node counts; `anatomy/src/terms.rs` asserts TSV field counts.
- Fallible IO returns `io::Result` (`app/src/preferences.rs`, `locale::select`); UI surfaces a `save_failed` flag (`app/src/ui/mod.rs`).
- `try_normalize().unwrap_or_else(...)` fallbacks in mesh tangents (`anatomy/src/mesh.rs`).
- Logging via `tracing` macros; `init_logging` sets defaults, `RUST_LOG` overrides (`app/src/lib.rs`).

## Cross-Cutting Concerns

**Logging:** `tracing` + `tracing-subscriber` (stderr desktop) / `tracing-android` (logcat). `--verbose` → trace level; default `warn,pulse_atlas=info`.
**Validation:** Startup asserts in atlas build; test assertions pin physiology (`simulation/tests/model.rs`) and atlas invariants (`anatomy/tests/atlas.rs`, `anatomy/tests/junctions.rs`); capture tests verify GPU/CPU parity.
**Authentication:** Not applicable — fully offline app, no network or identity layer.

---

*Architecture analysis: 2026-12-16*
