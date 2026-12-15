# Codebase Structure

**Analysis Date:** 2026-12-16

## Directory Layout

```
heart/
├── Cargo.toml            # workspace: members app/anatomy/simulation, default-members=["app"]
├── Cargo.lock            # committed; always build with --locked
├── AGENTS.md              # contributor rules (verification commands, env vars)
├── README.md              # launch requirements, controls, Blender export notes
├── MODEL.md               # physiology formulas + parameter limits (contract)
├── DESIGN.md              # UI type scale and palette spec (§2 tokens)
├── BUGS.md                # known-issue log
├── anatomy/               # lib: procedural structures, mesh, vessel graph, terms
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs         # Atlas, Part, Kind, Id constants, Atlas::build()
│   │   ├── graph.rs       # Connections, index_routes(), label()
│   │   ├── terms.rs       # vessel term lookup (LazyLock over vessels.tsv)
│   │   ├── vessels.tsv    # latin/russian/greek term table (embedded)
│   │   ├── mesh.rs        # Vertex, Mesh, surface/tube tessellators, Mesh builders
│   │   ├── mesh/junction.rs  # sews vessel rims at flow junctions
│   │   ├── network.rs     # Branch, Atlas::path(), shared vessel info strings
│   │   └── network/{head,thorax,limbs,abdomen}.rs  # region vessel builders
│   ├── examples/
│   │   ├── export.rs      # one-way OBJ export → target/atlas/ (Blender)
│   │   └── catalog.rs     # atlas catalog dump
│   └── tests/
│       ├── atlas.rs       # atlas invariant tests
│       └── junctions.rs   # junction stitching tests
├── simulation/            # lib: cardiac timing, pressure/flow, ECG, blood
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs         # Params, Sim, Sim::tick(), microscopic_distance()
│   │   ├── heart.rs       # Beat (phase naming, motion curves)
│   │   ├── ecg.rs         # ecg(), History (250 Hz samples), HZ/HISTORY consts
│   │   └── blood.rs       # profile(), Segment, Cell, Segments, Blood
│   ├── examples/performance.rs
│   └── tests/model.rs     # hardcoded physiology assertions (5.04 L/min, 120/80)
├── app/                   # bin pulse-atlas + lib (cdylib for Android)
│   ├── Cargo.toml         # crate-type ["cdylib","lib"]; per-target deps
│   ├── assets/            # cutaway.glb, human-heart.glb (embedded via include_bytes)
│   ├── src/
│   │   ├── main.rs        # desktop entry (eframe run_native)
│   │   ├── lib.rs         # module tree, init_logging, android_main
│   │   ├── config.rs      # AppConfig::from_desktop / from_android
│   │   ├── preferences.rs # persisted language/theme to OS config dir
│   │   ├── locale.rs      # Language enum, tr(), atomic LANGUAGE global
│   │   ├── greek.rs       # Greek translations (wired via #[path] in locale.rs)
│   │   ├── theme.rs       # Theme/Palette, atomic THEME global
│   │   ├── camera.rs      # Pose, Camera, view/projection, picking
│   │   ├── exterior.rs    # Grab3D cutaway/heart GLB load + LANDMARKS
│   │   ├── realism.rs     # Low/Medium/High detail selection
│   │   ├── renderer.rs    # Frame, Geometry, Gpu, Draw, pipelines, assert_parity
│   │   ├── frame.wgsl     # shared shader prelude (Frame/Segment/Cell structs)
│   │   ├── scene.wgsl     # scene pass (organs, vessels, cells)
│   │   ├── flow.wgsl      # compute pass: particle advance along segments
│   │   ├── capture.rs     # #[ignore] offscreen capture/parity tests
│   │   └── ui/
│       ├── mod.rs         # ui::Atlas app state + render/update entry
│       ├── panels.rs      # desktop nav + parameter panels
│       ├── viewport.rs    # 3D viewport interaction, mode/circuit/follow logic
│       ├── mobile.rs      # compact layout + iOS safe-area insets
│       ├── directory.rs   # searchable atlas directory (paginated)
│       └── widgets.rs     # low-level painter helpers (line/txt/mono/left/icon/box)
├── packaging/
│   ├── android/           # Gradle project (gradlew assembleDebug), cargo-ndk jniLibs
│   │   └── app/src/main/{assets,jniLibs}/
│   ├── ios/               # Info.plist, package.sh, smoke.sh
│   └── macos/             # Info.plist, package.sh, PulseAtlas.icns
├── .github/workflows/     # ci.yml, android.yml, ios.yml, continuous-release.yml, recover-mobile.yml
├── docs/                  # screenshots (Preview.png, HeartSection.jpg, …)
└── .planning/             # GSD planning docs (PROJECT/REQUIREMENTS/ROADMAP/STATE)
```

## Directory Purposes

**`anatomy/src/`:**
- Purpose: Procedural cardiovascular atlas — geometry, graph, terminology.
- Contains: `Atlas`/`Part`/`Kind`/`Id` core, mesh tessellators, per-region network builders.
- Key files: `anatomy/src/lib.rs`, `anatomy/src/network.rs`, `anatomy/src/mesh.rs`.

**`simulation/src/`:**
- Purpose: Physiological model — timing, pressure, ECG, blood transport.
- Contains: `Params`/`Sim`/`Beat`/`History`/`Blood`/`Segments`.
- Key files: `simulation/src/lib.rs`, `simulation/src/blood.rs`.

**`app/src/`:**
- Purpose: Presentation — window, rendering, UI, platform config, capture tests.
- Contains: ui::Atlas state machine, wgpu renderer, shaders, locale/theme/prefs.
- Key files: `app/src/main.rs`, `app/src/lib.rs`, `app/src/ui/mod.rs`, `app/src/renderer.rs`.

**`app/src/ui/`:**
- Purpose: egui layout split into focused submodules, all `impl Atlas` extensions via `pub(super)` methods.
- Key files: `panels.rs`, `viewport.rs`, `mobile.rs`, `directory.rs`, `widgets.rs`.

**`packaging/`:**
- Purpose: Per-platform build wrappers (Gradle APK, iOS/macOS bundle scripts). Android `jniLibs` holds cargo-ndk output — generated, not source.

**`.planning/`:**
- Purpose: GSD planning documents; not part of the build.

## Key File Locations

**Entry Points:**
- `app/src/main.rs`: desktop binary entry (`eframe::run_native`).
- `app/src/lib.rs` `android_main`: Android NativeActivity entry.
- `anatomy/examples/export.rs`: OBJ export tool.

**Configuration:**
- `Cargo.toml`: workspace, resolver 3, edition 2024, `[profile.dev] debug=0`, workspace deps (glam, bytemuck, tracing, tracing-subscriber).
- `app/Cargo.toml`: per-target deps — eframe wgpu/x11/wayland desktop; android-native-activity + winit 0.30 + tracing-android on Android; raw-window-handle + objc2-ui-kit on iOS.
- `app/src/config.rs`: startup config sources (argv flags, env vars, `assets/config.json`).
- `app/src/preferences.rs`: persisted prefs (XDG / macOS Application Support / Windows APPDATA; temp dir under `cfg!(test)`).

**Core Logic:**
- `anatomy/src/lib.rs`: atlas construction + `Id` constants (RA=0 … AORTA=11).
- `simulation/src/lib.rs`: `Sim::tick`, `Params::pressure/output/velocity`.
- `app/src/ui/mod.rs`: `Atlas::new` (:122), `render` (:283), `update` (:441).
- `app/src/renderer.rs`: `Gpu::new` (:211), shader assembly (:260/:282), `assert_parity` (:524).

**Testing:**
- `simulation/tests/model.rs`: physiology assertions (contract with MODEL.md).
- `anatomy/tests/atlas.rs`, `anatomy/tests/junctions.rs`: atlas invariants.
- `app/src/capture.rs`: `#[ignore]` GPU capture/parity tests.

**Shaders:**
- `app/src/frame.wgsl`: shared prelude for both passes.
- `app/src/scene.wgsl`: scene rendering.
- `app/src/flow.wgsl`: compute shader (workgroup 64) integrating cell positions.

## Naming Conventions

**Files:**
- snake_case modules: `ui/mod.rs`, `renderer.rs`, `blood.rs`; submodules as directories (`mesh/junction.rs`, `network/thorax.rs`) or sibling files wired with `#[path]` (`app/src/locale.rs` → `app/src/greek.rs`).
- Test files live in `<crate>/tests/` (integration style); capture tests are an inline `#[cfg(test)]` module in `app/src/lib.rs`.

**Directories:**
- Crate root per workspace member; `src/` for lib code; `examples/` for tool binaries; region builders grouped under `anatomy/src/network/`.

**Code:**
- Types PascalCase (`Atlas`, `Beat`, `Sim`); functions snake_case; constants UPPER_CASE (`RA`, `HZ`); i18n keys are English strings passed to `tr("…")`; numeric `Id`s are internal, never user-facing.
- UI submodule methods use `pub(super)` visibility within `app/src/ui/`; widget helpers are `pub` from `app/src/ui/widgets.rs`.

## Where to Add New Code

**New anatomical structure / vessel:**
- Primary code: `anatomy/src/network/<region>.rs` (or `anatomy/src/network.rs` for shared helpers); register the part in `Atlas::build()` (`anatomy/src/lib.rs`).
- Terminology: add a row to `anatomy/src/vessels.tsv` if it needs latin/russian/greek terms.
- Tests: `anatomy/tests/atlas.rs`.

**New physiology / formula:**
- Primary code: `simulation/src/lib.rs` or `simulation/src/heart.rs` / `simulation/src/blood.rs`.
- Contract check: update `MODEL.md` first, then assertions in `simulation/tests/model.rs`.

**New UI panel / control:**
- Desktop panels: `app/src/ui/panels.rs`; viewport interaction: `app/src/ui/viewport.rs`; compact/mobile: `app/src/ui/mobile.rs`; low-level painting: `app/src/ui/widgets.rs`.
- App state fields go on `ui::Atlas` in `app/src/ui/mod.rs`; expose via `pub(super)` helpers.

**New rendering / shader behavior:**
- Rust GPU layer: `app/src/renderer.rs` (uniforms in `renderer::Frame`).
- Shader code: pass-specific in `app/src/scene.wgsl` / `app/src/flow.wgsl`; shared declarations only in `app/src/frame.wgsl` (concatenated prelude — never duplicate).
- Keep `Pod` structs byte-aligned with their WGSL mirrors.

**New setting / preference:**
- Startup source: `app/src/config.rs` (desktop argv/env; Android `config.json` key).
- Persistence: `app/src/preferences.rs` keys via `save`/`load`.

**Utilities:**
- Shared helpers: `app/src/ui/widgets.rs` (UI), `anatomy/src/lib.rs` (`v` alias, `Kind` helpers), region builders in `anatomy/src/network/`.

## Special Directories

**`packaging/android/app/src/main/jniLibs/`:**
- Purpose: cargo-ndk-built native libs (arm64-v8a, x86_64) consumed by Gradle.
- Generated: Yes (by CI / local `cargo ndk`).
- Committed: The local `build/` and `.gradle/` dirs are artifacts, not source.

**`target/`:**
- Purpose: Cargo build output; also OBJ export destination (`target/atlas/`) and capture PNGs.
- Generated: Yes. Committed: No.

**`.planning/`:**
- Purpose: GSD planning state (PROJECT.md, ROADMAP.md, STATE.md).
- Generated: By GSD tooling. Committed: Yes (project-local planning).

**`app/assets/`:**
- Purpose: Embedded GLB models (`cutaway.glb`, `human-heart.glb`) pulled in via `include_bytes!` in `app/src/exterior.rs`; ships inside the binary.

---

*Structure analysis: 2026-12-16*
