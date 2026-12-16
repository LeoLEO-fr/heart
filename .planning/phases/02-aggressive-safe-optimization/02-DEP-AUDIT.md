# 02-DEP-AUDIT.md — DEP-01 dependency audit (Wave 5 / plan 02-05)

**Phase:** 02-aggressive-safe-optimization · **Date:** 2026-12-16 · **Requirement:** DEP-01
**Decisions:** D-06 (audit = deliverable), D-15 (no unjustified additions), D-16 (unsafe whitelist)

Use-site line refs RE-VERIFIED at the execution HEAD (post waves 1-4), not copied from stale research.
No dependency was added or removed in this task — the audit CONFIRMS minimization. Cargo.lock unchanged.

## Per-dependency evidence table

| Crate | Declared in | Features | Use-site evidence (file:line at HEAD) | Verdict |
|---|---|---|---|---|
| gltf 1.4 | app/Cargo.toml | default-features=false, utils (utils=[] empty feature) | exterior.rs:47-53 (Glb::from_slice, Document::from_json), :82 (image::Source) | Keep |
| image 0.25 | app/Cargo.toml | default-features=false, jpeg | exterior.rs:4 (RgbaImage), :111 (load_from_memory_with_format) | Keep |
| anatomy (path) | app, simulation | — | pervasive (Atlas, Mesh, Vertex, blood.rs, mesh builders) | Keep |
| simulation (path) | app | — | renderer.rs, capture.rs (Sim, Blood) | Keep |
| glam 0.30 | workspace + anatomy + simulation + app | — | anatomy/mesh.rs, simulation/blood.rs, app/ui, exterior.rs, camera.rs | Keep |
| bytemuck 1 (derive) | workspace + anatomy + simulation + app | derive | anatomy/mesh.rs, simulation/blood.rs, app/renderer.rs (cast_slice) | Keep |
| wgpu 24 | app/Cargo.toml | default-features=false, wgsl (naga frontend) | renderer.rs, capture.rs, ui/mod.rs, ui/viewport.rs, exterior.rs, main.rs, lib.rs | Keep |
| tracing 0.1 | workspace + app + simulation | — | app/lib.rs, ui/mod.rs, ui/widgets.rs, main.rs, simulation/lib.rs | Keep |
| tracing-subscriber 0.3 (env-filter) | workspace + app | env-filter | app/lib.rs:29-53 (init_logging) | Keep |
| eframe 0.31 | app (desktop/android cfg) | wgpu + fonts + x11/wayland (desktop), android-native-activity (android) | main.rs, lib.rs, ui/mod.rs, camera.rs, theme.rs, renderer.rs, capture.rs | Keep |
| winit 0.30 | app (android cfg ONLY) | — | lib.rs:64 (android_main, winit::platform::android::activity) | Keep — parallel Android port session owns it |
| tracing-android 0.2 | app (android cfg ONLY) | — | lib.rs (android logging) | Keep — parallel Android port session owns it |
| raw-window-handle 0.6 | app (ios cfg ONLY) | — | ui/mobile.rs:10 (HasWindowHandle, RawWindowHandle) | Keep — parallel iOS port session owns it |
| objc2-ui-kit 0.2.2 | app (ios cfg ONLY) | UIView, UIGeometry | ui/mobile.rs:19 (UIView cast) | Keep — parallel iOS port session owns it |
| pollster 0.4 (dev) | app/Cargo.toml | — | capture.rs (block_on) | Keep |
| png 0.17 (dev) | app/Cargo.toml | — | capture.rs (PNG encode) | Keep |
| criterion 0.8 (dev) | app + anatomy + simulation | default-features=false, cargo_bench_support ONLY | 6 bench functions: simulation blood_init/cpu_particles/parallel_advance, anatomy atlas_build (incl. mesh_vessels fn), app asset_decode | Keep — measurement instrument (D-10 minimal features) |

## Finding: ZERO unused direct dependencies

Every direct dependency declared in app/Cargo.toml, anatomy/Cargo.toml, and simulation/Cargo.toml has a
verified use site at the execution HEAD (table above). No removal candidate exists. The workspace
[workspace.dependencies] (glam, bytemuck, tracing, tracing-subscriber) are consumed by the members.
Feature sets are already minimal: gltf utils=[] (empty), wgpu wgsl=naga-frontend, image jpeg-only,
eframe per-OS features, criterion cargo_bench_support-only. Cargo.lock holds 371 packages; --locked is
passed on every cargo command (lock committed).

## rayon non-adoption justification (D-15)

rayon 1.12.0 exists on crates.io but is NOT adopted. No written measurement justification exists for it:
- The parallelism experiment (D-12, wave 4) was measured with std::thread scoped chunks and produced a
  NEGATIVE result (parallel 154.07 ms vs single-thread 92.747 ms, -66% — per-frame thread-spawn overhead
  dominates on this cheap-per-cell workload). See 02-METRICS-parallel.md.
- rayon would add a dependency chain (rayon -> rayon-core -> crossbeam) without a justified benefit, since
  the measured std::thread approach already regresses. D-15 forbids additions without written measurement
  justification. Therefore rayon is rejected; std::thread measurement stands as the documented result.

## Unsafe whitelist documentation (D-16)

Phase 2 introduces ZERO new unsafe. The SAFETY-01 grep gate whitelists EXACTLY two pre-existing sites,
both platform-boundary code owned by the parallel iOS/Android port sessions — NOT touched by this phase:

- app/src/ui/mobile.rs:19 — iOS safe-area inset via raw window handle (UIView cast), cfg-guarded to iOS.
- app/src/lib.rs:63 — #[unsafe(no_mangle)] android_main export for the Android C ABI surface.

Grep command and output (only the two whitelisted sites appear):

    grep -rn 'unsafe' --include='*.rs' app/src anatomy/src simulation/src \
      | grep -v -e 'mobile.rs:19' -e 'lib.rs:63'
    (empty — no unsafe outside the whitelist)

git diff confirms neither site was modified by any wave 1-5 commit.

## Cargo.lock state

Cargo.lock is committed; --locked passed on every cargo build/test/bench command in waves 1-5. The only
lock change in Phase 2 was the wave-3 app-side criterion dev-dep reference (+1 line, no new packages).

## Verdict

DEP-01 satisfied: the audit document IS the deliverable. Zero unused deps confirmed with re-verified grep
evidence; rayon non-adoption justified in writing (D-15); unsafe whitelist documented (D-16); no dep
added/removed; Cargo.lock unchanged; local commit only.