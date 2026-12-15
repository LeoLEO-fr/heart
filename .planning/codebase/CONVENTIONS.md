# Coding Conventions

**Analysis Date:** 2026-12-16

## Naming Patterns

**Files:**
- All lowercase snake_case, one word or module-named: `anatomy/src/graph.rs`, `simulation/src/blood.rs`, `app/src/renderer.rs`
- Platform/data companions get their own file and are pulled in via `#[path]`: `app/src/locale.rs` loads `#[path = "greek.rs"] mod greek;` (translation data lives in `app/src/greek.rs`)
- Network subdivisions are named by body region: `anatomy/src/network/head.rs`, `thorax.rs`, `abdomen.rs`, `limbs.rs`

**Functions/methods:**
- snake_case; verbs describe behavior: `Atlas::build()`, `Sim::tick(elapsed)`, `Beat::motion(sv)`, `Atlas::ipsilateral(name, reference)`
- Small helpers are closures bound to a noun: `let smooth = |a: f32, b: f32| ...` (`simulation/src/heart.rs`), `let make = |format, sample_count| ...` (`app/src/capture.rs`)
- Free functions for pure helpers, private to the module: `fn smooth(nodes: &[Vec3]) -> Vec<Vec3>` (`anatomy/src/lib.rs`), `fn config_bool(json: &str, key: &str) -> Option<bool>` (`app/src/config.rs`)

**Constants:**
- SCREAMING_CASE anatomical ids, exported from `anatomy/src/lib.rs`: `pub const RA: usize = 0; ... pub const AORTA: usize = 11;`
- Env-var and config keys are SCREAMING_CASE string literals: `"PULSE_CPU"`, `"PULSE_PHONE"` (`app/src/capture.rs`, `app/src/config.rs`)

**Types:**
- PascalCase structs/enums: `Part`, `Beat`, `Params`, `Sim`, `Language`, `AppConfig`
- Enum variants are often imported flat for terse matching: `use Kind::*;` (`anatomy/src/lib.rs`), `use Language::*;` (`app/src/locale.rs`)
- Type aliases for ids: `pub type Id = usize;` (`anatomy/src/lib.rs`)
- GPU-facing structs use `bytemuck` (workspace dep with `derive` feature) — see `Vertex` in `anatomy/src/mesh.rs`

## Code Style

**Formatting:**
- rustfmt defaults; **no `rustfmt.toml` exists**. Verified by `cargo fmt --all --check` (CI: `.github/workflows/ci.yml`). Keep to rustfmt defaults; do not introduce alternate style.

**Linting:**
- clippy with warnings-as-errors: `cargo clippy --locked --workspace --all-targets -- -D warnings` (CI and AGENTS.md verification block). No `clippy.toml`.

**Dependency discipline (important):**
- Workspace deps centralized in `Cargo.toml` `[workspace.dependencies]` (glam, bytemuck, tracing, tracing-subscriber). Members reference them via `glam.workspace = true`.
- Deliberately minimal deps — **no serde**: Android config parsing is a hand-rolled minimal JSON lookup (`config_bool` in `app/src/config.rs`, with an explicit comment saying serde is avoided). Keep new deps minimal and workspace-shared.
- Always pass `--locked`; `Cargo.lock` is committed.

## Module Organization

**Pattern:** Small crate roots declare modules and re-export the public surface:
- `anatomy/src/lib.rs`: `mod graph; pub use graph::Connections;` — private modules, curated `pub use`
- `simulation/src/lib.rs`: `pub mod blood; mod ecg; mod heart; pub use blood::Cell; pub use ecg::*; pub use heart::*;`
- `app/src/lib.rs`: full module tree shared between desktop bin and Android cdylib (`crate-type = ["cdylib", "lib"]`)

**Follow this:** new modules go private (`mod foo;`) with explicit re-exports in the crate root unless genuinely public API. Glob re-export only within simulation (`pub use ecg::*;`).

**Cross-target code:** platform divergence uses `#[cfg(target_os = "android")]` / `#[cfg(not(target_os = "android"))]` and `cfg!(target_os = "ios")` / `cfg!(target_vendor = "apple")` — see `app/src/lib.rs` (`init_logging` has two cfg-gated definitions; `android_main` under `#[unsafe(no_mangle)]`).

## Error Handling

**No Result plumbing in library code:** no `anyhow`/`thiserror` anywhere; library functions return values or `Option`:
- Lookup APIs return `Option`: `Atlas::unique(&self, name: &str) -> Option<Id>`, `Atlas::ipsilateral(...) -> Option<Id>` (`anatomy/src/lib.rs`)
- Internal invariants use bare `unwrap` when the precondition is structural: `self.parts[*b.out.last().unwrap()].points.last().unwrap()` (`anatomy/src/network.rs`)
- Embedded/immutable data uses `expect` with a human message: `gltf::Glb::from_slice(bytes).expect("embedded heart GLB")` (`app/src/exterior.rs`), `.expect("valid logcat tag")` (`app/src/lib.rs`), `.expect("wgpu required")` (`app/src/main.rs`)
- Fallback defaults via `unwrap_or` / `unwrap_or_else`: `EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default))` (`app/src/lib.rs`), `.unwrap_or_else(|| Language::from_code(...))` (`app/src/config.rs`), `.unwrap_or(Vec3::Y)` (`anatomy/src/mesh.rs`)
- Only two `Result` surfaces: `fn main() -> eframe::Result` (`app/src/main.rs`) and persistence `locale::select(...) -> std::io::Result<()>` (`app/src/locale.rs`).

**Follow this:** return `Option<Id>` for lookups that may miss; `expect("...")` for embedded/compile-time data that cannot fail; avoid introducing an error-handling crate.

## Logging

**Framework:** `tracing` (+ `tracing-subscriber` desktop, `tracing-android` Android).

**Patterns:**
- Structured fields, message last: `tracing::trace!(dt, phase = self.beat.phase, travel, pulse, paused = self.paused, "sim tick")` (`simulation/src/lib.rs`); `tracing::info!(version = env!("CARGO_PKG_VERSION"), verbose = config.verbose, "Pulse Atlas starting")` (`app/src/main.rs`)
- Verbosity is a product behavior: without `--verbose` only warn/pulse_atlas info shows; with it, trace-level per-frame events. `RUST_LOG` overrides via EnvFilter (`app/src/lib.rs`).
- Add new per-frame/per-beat logs at `trace!`, startup/config at `info!`.

## Comments

**When to Comment:**
- Module-level `//!` docs state domain constraints and platform rationale, not history: `//! Coordinates are centimetres. +X is patient left, +Y superior, +Z anterior.` (`anatomy/src/lib.rs`); `//! Keep English keys stable for anatomy lookup and mesh export.` (`app/src/locale.rs`); the Android parser comment explains the no-serde choice (`app/src/config.rs`)
- Inline comments explain *why* a non-obvious formula or invariant holds: `// Reference resistance split between fixed and adjustable vessels.` (`simulation/src/lib.rs`), `// At the UV wrap, the duplicate vertex must stay coincident even during animation.` (`anatomy/tests/junctions.rs`)
- Test comments tie assertions to the physiology model (`// At 4, 8 and 12 ms, the first 2 ms were still at 60 BPM.` — `simulation/tests/model.rs`)

**Doc comments:** `///` on public API items (`/// Look up an anatomical term across sides and subdivisions.`, `/// Initialize logging.`). Rustdoc links (`[`crate::config::AppConfig`]`) are used in `app/src/locale.rs`.

**No TODO/FIXME markers** exist anywhere — fix issues inline, don't defer.

## Function Design

- Take `self` by value for small Copy types: `pub fn output(self) -> f32`, `pub fn motion(self, sv: f32) -> [f32; 4]` (`simulation/src/lib.rs`, `simulation/src/heart.rs`)
- Return tuples/arrays for small fixed results instead of newtypes: `pressure(self) -> (f32, f32)`, `tick(&mut self, ...) -> [f32; 4]`
- Borrow atlas parts as `&anatomy::Part` parameters (`Sim::microscopic_distance`)
- `f32` literals written with trailing-dot style: `0.`, `5.04`

## Module Design

**Exports:** curated re-export lists in crate roots (see Module Organization). No barrel files beyond crate roots; the only `mod.rs`-style indirection is `app/src/ui/mod.rs` with sibling files (`panels.rs`, `viewport.rs`, `widgets.rs`, `directory.rs`, `mobile.rs`).

## Platform & Config Conventions

- Language selection scans argv (`--en`, `--el`, `--verbose`) in `AppConfig::from_desktop` (`app/src/config.rs`); env vars are only for test/force flags (`PULSE_CPU`, `PULSE_THEME`, `PULSE_PHONE`, `PULSE_TEST_GREEK`, `SMALL`, `PULSE_JOINTS`).
- Persisted preferences go through `app/src/preferences.rs` (`load`/`save`), never direct file IO in UI code.
- Global UI state uses atomics with `Ordering::Relaxed`: `static LANGUAGE: AtomicU8` (`app/src/locale.rs`), same pattern in `app/src/theme.rs`. Follow per-subsystem `init(...)`/getter pairs.

## Physiological Constants

- Magic numbers in `simulation/` are calibrated against `MODEL.md` and asserted in `simulation/tests/model.rs` (output 5.04 L/min, 120/80 mmHg at defaults). Change physiology only with MODEL.md + `simulation/tests/model.rs` updates together.

---

*Convention analysis: 2026-12-16*