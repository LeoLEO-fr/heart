<!-- generated-by: gsd-doc-writer -->
# AGENTS.md

Pulse Atlas: offline Rust/wgpu/Vulkan/egui educational simulator of circulation. UI defaults to Russian; `--en` switches to English (checked by scanning argv, not an env var). `--verbose` logs everything to the terminal via `tracing`; without it only info/warnings show (`RUST_LOG` overrides). GPL-3.0-only.

## Workspace

- Members: `anatomy` (lib: procedural structures, mesh, vessel graph), `simulation` (lib: cardiac timing, pressure/flow, ECG), `app` (bin `pulse-atlas`; window, renderer, shaders, UI).
- Deps: `simulation` → `anatomy`; `app` → both. `default-members = ["app"]`, so bare `cargo build/test/run` only touches the app crate — pass `--workspace` for everything.
- No runtime assets: all geometry, shaders, and fonts ship in the binary. `anatomy/examples/export.rs` is a one-way OBJ export to `target/atlas/` (Blender import).
- `resolver = "3"`, edition 2024, `[profile.dev] debug=0`. Cargo.lock is committed — keep passing `--locked`.

## Shaders

`app/src/renderer.rs` builds shaders with `include_str!`: `frame.wgsl` is a shared prelude concatenated before **both** `scene.wgsl` and `flow.wgsl`. Anything declared in `frame.wgsl` is available in both; don't duplicate it there, and remember edits affect both passes.

## Verification

Run from the workspace root:

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

- The capture tests are `#[ignore]` ("needs a Vulkan ICD") and need a Vulkan driver but no window server; they are deliberately excluded from the plain test suite so it works on build machines without Vulkan:

```sh
cargo test --locked capture -- --ignored --nocapture
SMALL=1 PULSE_CPU=1 cargo test --locked capture -- --ignored
```

- `SMALL=1` renders at 960×660 instead of 1408×940; `PULSE_PHONE` switches to the phone-portrait/landscape layouts (`landscape` → 832×390, any other value → 384×844); `PULSE_CPU=1` forces CPU particle updates (also read by `ui/mod.rs`); `PULSE_THEME=light` renders the light theme and writes `{name}-light.png` instead of overwriting the dark captures; `PULSE_TEST_GREEK` forces the Greek UI. The capture tests overwrite the same PNGs under `target/`; on compute adapters they compare GPU output against CPU integration, so avoid running them concurrently with edits that change physics.
- `WGPU_BACKEND` (standard wgpu override) works for troubleshooting backends.

## Further reading

- `README.md`: launch requirements, controls, Blender export notes.
- `MODEL.md`: formulas, parameter limits, and simplifying assumptions — check it before changing physiology in `simulation/` or assertions in `simulation/tests/model.rs` (which hardcode expected values like 5.04 L/min output and 120/80 mmHg).
