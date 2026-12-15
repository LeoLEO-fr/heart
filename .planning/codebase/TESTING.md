# Testing Patterns

**Analysis Date:** 2026-12-16

## Test Framework

**Runner:**
- std `cargo test` only — no external test framework or property-testing crate.
- Commands (always from workspace root, per AGENTS.md):

```bash
cargo test --locked --workspace               # Run all default tests
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo test --locked capture -- --ignored      # Vulkan capture tests
SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored --nocapture
```

- `default-members = ["app"]` in `Cargo.toml`, so **bare `cargo test` only tests the app crate** — always pass `--workspace`.
- dev-dependencies in `app/Cargo.toml`: `pollster = "0.4"` (block_on for wgpu in capture tests) and `png = "0.17"` (PNG writing).

**Assertion Library:** std `assert!`, `assert_eq!`, `assert_ne!` only.

## Test File Organization

**Location — three coexisting patterns:**
1. Integration tests in `tests/`: `anatomy/tests/atlas.rs`, `anatomy/tests/junctions.rs`, `simulation/tests/model.rs`
2. Inline unit tests next to the code they cover (small, single-function scope):
   - `anatomy/src/lib.rs` → `smooth_short_paths()`
   - `simulation/src/lib.rs` → `subframe_motion_survives_long_sessions()`
   - `app/src/locale.rs` (`#[cfg(test)] mod tests` at bottom), plus tests in `app/src/realism.rs`, `app/src/theme.rs`, `app/src/exterior.rs`, `app/src/ui/directory.rs`, `app/src/renderer.rs`
3. GPU capture suite as a cfg-gated module: `#[cfg(test)] mod capture;` in `app/src/lib.rs` → `app/src/capture.rs`

**Naming:** descriptive sentence-style names stating the invariant, not the mechanism:
- `units_and_calibration`, `valves_are_exclusive_and_synchronized`, `clock_and_pause` (`simulation/tests/model.rs`)
- `only_heart_ports_have_open_vessel_rims`, `meshes_are_finite_and_indexed`, `vessel_walls_preserve_flow_centerlines` (`anatomy/tests`)
- `subframe_motion_survives_long_sessions` (name = the property protected)

**Structure:**
```rust
// integration test — build the real fixture, assert domain invariants
#[test]
fn tracers_traverse_both_loops() {
    let a = Atlas::build();
    let b = blood::Blood::new(&a);
    let mut sim = Sim::default();
    // drive ticks, collect observations, then assert counts/values
}
```

## Test Structure

**Patterns observed:**
- Build the real system, no stubs: `let a = Atlas::build(); let b = blood::Blood::new(&a); let mut sim = Sim::default();` (`simulation/tests/model.rs`)
- Struct-update syntax for seeded state: `let mut long = Sim { travel: 1e8, steady: 1e8, ..Sim::default() };` (`simulation/src/lib.rs`)
- Phase sweeps for continuous invariants: `for k in 0..1000 { ... Beat { phase: k as f32 / 1000. } ... }` (`simulation/tests/model.rs`)
- Float comparisons with explicit tolerances: `assert!((p.velocity() - 19.2).abs() < 0.1);` — never raw `==` on floats except exact-zero checks like `assert_eq!(out * inlet, 0.)`
- Failure messages carry diagnostic context: `assert!(last.distance(p.points[0]) < 0.0001, "gap before {} {:?}", p.name, ...);` and inline-capture `assert!(..., "{name}")` (`anatomy/tests/atlas.rs`)
- `println!` summary output for scale checks (`tracers_traverse_both_loops`)

## Mocking

**Framework: none — nothing is mocked.** Tests construct real `Atlas`/`Sim`/`Blood` fixtures; the simulation is deterministic (fixed tracers, phase arithmetic), so no randomness controls are needed.

**What to Mock:** nothing in this codebase. Prefer:
- Deterministic seeding over mocks: fixed `Beat { phase }` inputs, explicit tick counts (`for _ in 0..100 { sim.tick(0.01); }`)
- Long-session drift checks by seeding large state (`travel: 1e8`) rather than mocking time

**What NOT to Mock:** GPU/pipeline behavior — capture tests exercise the real wgpu/egui pipeline offscreen instead of mocking it (`app/src/capture.rs`).

## Fixtures and Factories

**Test Data:**
- Primary fixture: `Atlas::build()` (`anatomy/src/lib.rs`) — the full anatomical model; no JSON/CSV fixtures exist.
- Physiological reference values are hardcoded constants matching `MODEL.md`: 5.04 L/min output, 120/80 mmHg defaults; `Params::default()` is the calibration baseline (`simulation/src/lib.rs`, `simulation/tests/model.rs`).
- Mesh fixtures: every `Mesh::*` constructor is exercised for finiteness/index bounds (`anatomy/tests/atlas.rs` `meshes_are_finite_and_indexed`).

**Location:** fixtures live inside test functions and library constructors — no `fixtures/` directory.

## Coverage

**Requirements:** None enforced. No coverage tooling (no tarpaulin/llvm-cov config, no CI coverage step).

**View Coverage:** not configured.

**CI gate** (`.github/workflows/ci.yml`): `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`.

## Test Types

**Unit Tests:** inline `#[test]` in source files for single-function behavior (`smooth_short_paths`, `subframe_motion_survives_long_sessions`, locale/theme/realism tests in `app/src/`).

**Integration Tests:** `tests/` directories asserting cross-module invariants — topology continuity, mesh/rim welding, ECG history, route completeness (`anatomy/tests/atlas.rs`, `anatomy/tests/junctions.rs`, `simulation/tests/model.rs`).

**GPU Capture Tests (screenshot regression):** `app/src/capture.rs` — a single `#[ignore = "needs a Vulkan ICD"] fn capture()` that runs the real egui callback offscreen through wgpu, renders named screens, compares GPU vs CPU particle integration, and writes PNGs under `target/`.
- Run explicitly: `cargo test --locked capture -- --ignored --nocapture`; variants via env vars: `SMALL=1` (960×660), `PULSE_PHONE` (`landscape` → 832×390, any other value → 384×844), `PULSE_CPU=1` (CPU tracers), `PULSE_THEME=light`, `PULSE_TEST_GREEK`, `PULSE_JOINTS`.
- They overwrite shared PNG filenames — **do not run concurrently with edits that change physics**.

**E2E Tests:** none (capture tests are the closest analogue).

**Examples as verification aids (not tests):** `anatomy/examples/export.rs` (OBJ export), `anatomy/examples/catalog.rs`, `simulation/examples/performance.rs` — run via `cargo run --example <name>`; not asserted in CI.

## Common Patterns

**Async Testing:**
```rust
// app/src/capture.rs — pollster::block_on for wgpu, no async test runtime
let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).unwrap();
let (d, q) = pollster::block_on(adapter.request_device(&DeviceDescriptor::default(), None)).unwrap();
```

**Error Testing:** none — library code has no fallible Result paths to test (see CONVENTIONS.md); the only `unwrap` coverage is `capture.rs`'s `locale::select(...).unwrap()` on preference persistence.

**Invariant-over-sweep pattern (the house style):**
```rust
// Valves never open together, at every phase
for k in 0..1000 {
    let b = Beat { phase: k as f32 / 1000. };
    let [_, _, out, inlet] = b.motion(70.);
    assert_eq!(out * inlet, 0.);
}
```

**Graph-traversal assertion pattern:** BFS/DFS over `Atlas::links` with `seen` vectors and expected reachability counts (`one_connected_circulation_with_unique_selectable_names` in `anatomy/tests/atlas.rs`); geometry checks via `chunk_by`/`as_chunks::<3>()` on vertex/index streams (`anatomy/tests/junctions.rs`).

---

*Testing analysis: 2026-12-16*