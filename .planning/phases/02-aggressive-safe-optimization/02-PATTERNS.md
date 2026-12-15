# Phase 2: Aggressive Safe Optimization - Pattern Map

**Mapped:** 2026-12-16
**Files analyzed:** 12 (code/config modifications + 1 new test file + 1 new bench file + 1 doc deliverable)
**Analogs found:** 10 / 12 (route-table layout and OnceLock memoization need new patterns per RESEARCH.md)

All line references verified against HEAD fd6e630 by 02-RESEARCH.md and re-read during mapping. In-place optimization targets are their own closest analog; new files map to existing harness/test patterns.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `simulation/src/blood.rs` (modified) | model — shared GPU/CPU data layout | batch construction + per-frame CPU stepping | itself: `Blood::new` :54-140, `Segments` :31-48, `Cell::advance` :169-190 | exact (in-place) |
| `app/src/flow.wgsl` (modified) | compute kernel (shader) | streaming per-frame dispatch | itself: bindings group(0) 0-3, `@workgroup_size(64)` :8 | exact (in-place) |
| `app/src/renderer.rs` (modified) | renderer / buffer-upload path | request-response per-frame | itself: `Draw::prepare` :385-460, `Gpu::new` compute setup, `assert_parity` :524 | exact (in-place) |
| `app/src/exterior.rs` (modified) | asset service (GLB parse / JPEG decode) | file-I/O + transform | itself: `parse` :45, `decode` :54, `maps`, `load` :86 | partial — no memoization analog in repo; use std `OnceLock` (RESEARCH option 1, D-13) |
| `anatomy/src/lib.rs` (modified) | utility (path resampling) | transform | itself: `smooth()` :223-239 + test `smooth_short_paths` :242-247 | exact (in-place) |
| `anatomy/src/mesh.rs` (modified) | builder (mesh generation) | transform (vertex/index push loops) | itself: `tube()` :147-162, `surface()` :40-49, `network_mesh` :173-184 | exact (in-place) |
| `anatomy/src/network.rs` (modified, LOW priority) | builder (graph branches) | transform (vec clones) | itself: `supply` :123, `drain` :131, pair fn :158, fan :190, :541-553 | role-match (marginal win per RESEARCH — only if measured) |
| `simulation/benches/parallel_advance.rs` (NEW, D-12 microbench) | bench / test | batch measurement | `simulation/benches/cpu_particles.rs` (43-line whole-file analog) | exact |
| `simulation/tests/tracer.rs` (NEW: constant-sync + `Cell::advance` edge cases) | test | verification | `simulation/tests/model.rs` + RESEARCH Code Examples | exact |
| `Cargo.toml` workspace (modified — release-profile evaluation, D-07/D-14) | config | build configuration | itself: `[profile.dev] debug=0`, `[workspace.dependencies]` | exact (in-place) |
| Dependency audit doc (NEW, DEP-01 deliverable) | doc | — | RESEARCH.md §Dependency Audit table (grep evidence, zero unused deps) | content source |
| `app/src/ui/mod.rs` (NOT modified — gate awareness) | gating | request-response | compute-selection gate :140-149 reads `size_of_val(routes)` | reference only |

---## Pattern Assignments

### `simulation/src/blood.rs` (model, batch construction + CPU stepping) — D-01(d), MEM-01, D-11

**Analog:** itself — the hot path is the file being optimized. Two work items: (a) reserve/pooling in `Blood::new`, (b) optional route-table restructuring.

**Data-layout contract** (:31-48) — the shared CPU/GPU struct contract that flow.wgsl mirrors:
```rust
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Segment { pub start: [f32; 4], pub delta: [f32; 4], pub data: [f32; 4], pub gate: [f32; 4] }
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Cell { pub pos: [f32; 4], pub data: [f32; 4], pub state: [f32; 4] }
// A route is a contiguous range of indices into shared vessel geometry.
#[derive(Default)]
pub struct Segments { pub geometry: Vec<Segment>, pub routes: Vec<u32> }
impl Segments {
    pub fn storage_bytes(&self) -> usize {
        size_of_val(self.geometry.as_slice()) + size_of_val(self.routes.as_slice())
    }
}
impl std::ops::Index<usize> for Segments {
    type Output = Segment;
    #[inline]
    fn index(&self, i: usize) -> &Segment { &self.geometry[self.routes[i] as usize] }
}
```
Any route-table change must update `Index::index` AND flow.wgsl binding 3 in the SAME commit (Pitfall 2); `storage_bytes()` stays the MEM-01 measurement proxy (blood_init bench prints it).

**Allocation-reduction pattern** — `Blood::new` (:54-140) pushes without reserve at two sites: routes `extend(range.clone())` at :74 (dedup re-extend) and :109 (first extend), 757,685 entries total; geometry `push(...)` at :101, 65,245 pushes, no reserve.

Copy the construction-loop shape; add a pre-pass computing totals with the SAME filter as the build loop (:93 `if length < 0.00001 { continue; }`) so estimates are not under-sized (Pitfall 5):
```rust
segments.geometry.reserve(est_segments);
segments.routes.reserve(est_route_entries); // or drop to route-table (D-11)
```
Shared literals that must stay synced with flow.wgsl: stride 137 (:61), transit speeds 38/26 (:80-81), fill 0.68 (:130), golden-ratio 0.618034 (:134), pos clamp `s.start[3] * 0.26` clamped to 0.055..0.19.

**`Cell::advance` (:169-190)** — CPU half of the duplicated loop (comment: "Keep in sync with flow.wgsl"). Do not change semantics; the new edge-case unit test covers: gate rate<=0 break, wrap `k >= end -> first`, dt consumption across short segments without cutting bends.

**Reserve-only fallback (D-11):** if the route-table fails the parity gate → `git revert`; the low-risk alternative is reserve on the existing `routes: Vec<u32>` with zero layout change.

---

### `app/src/flow.wgsl` (compute kernel, streaming dispatch) — D-01(b), D-11

**Analog:** itself. Whole file (31 lines) is the analog. Prelude rule (AGENTS.md): `frame.wgsl` is concatenated BEFORE this file in `Gpu::new` — anything declared in frame.wgsl is available here; do not duplicate it.

**Binding pattern** (group(0); must mirror the bind-group entries built in `Gpu::new`, renderer.rs):
```wgsl
struct Segment { start:vec4f, delta:vec4f, data:vec4f, gate:vec4f }
struct Cell { pos:vec4f, data:vec4f, state:vec4f }
@group(0) @binding(1) var<storage,read> segments:array<Segment>;
@group(0) @binding(2) var<storage,read_write> cells:array<Cell>;
@group(0) @binding(3) var<storage,read> routes:array<u32>;
```
Route-table restructuring changes binding 3 (array of u32 → pairs of (base,len)) and the gather at :16/:28:
```wgsl
let s=segments[routes[k]];            // current indirection — sequential within a route
// route-table version: geometry index = table[pair].base + k_local
if k>=u32(state.w){k=u32(state.z);}   // :26 wrap — must match CPU blood.rs wrap
clamp(s.start.w*0.26,0.055,0.19)      // :29 — must match blood.rs pos expr
```
Workgroup constant `@workgroup_size(64)` (:8) ≡ renderer.rs dispatch `div_ceil(64)` — constant-sync test asserts both.
Honest limit (D-11): GPU latency is NOT measurable with the CPU-only harness; justification = measured memory reduction (3,030,740 B → ~10 KB) + capture parity at 0.001 tolerance.

---### `app/src/renderer.rs` (renderer/upload path, request-response) — D-01(a)/(c), D-11

**Analog:** itself. Three touch points, all inside `Draw::prepare` (:385-460) and `Gpu::new`:

**(1) CPU-fallback upload path** — the ONLY place the full 640,560 B seed write exists (Pitfall 1: GPU path uploads just 288 B Frame + 6,336 B microscopy per frame):
```rust
if self.frame.flow[0] > 0. {
    if let Some((pipe, group)) = &g.compute {
        #[cfg(test)]
        for c in &mut g.fallback { c.advance(&g.blood.segments, self.frame.flow) }
        let mut pass = enc.begin_compute_pass(&ComputePassDescriptor::default());
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, group, &[]);
        pass.dispatch_workgroups((g.blood.seeds.len() as u32).div_ceil(64), 1, 1);
    } else {
        for c in &mut g.fallback { c.advance(&g.blood.segments, self.frame.flow) }
        q.write_buffer(&g.instances, 0, bytemuck::cast_slice(&g.fallback)); // :449 full upload
    }
}
```
Optimization target: the `else` branch (:447-449) — throttle/avoid the full write-back or parallelize the advance loop (D-12). Reset path (:432) uploads seeds once. `q.write_buffer` already supports offset/length for partial writes (RESEARCH: no new mapping machinery needed).

**(2) Rebuild triggers inside the callback** (D-01(c), memoization consumer):
```rust
// :395-401 — Model::new on (realism, cutaway) change; clears vessels cache on High toggle
if g.model.as_ref().map(|m| (m.level, m.cutaway)) != Some((self.realism, cutaway)) { ... }
// :412 — vessel geometry built on first use per detail level
g.vessels[usize::from(self.detail)].get_or_insert_with(|| { ... Geometry::new(d, mesh) });
```
`Model::new` (:401 area) calls `crate::exterior::load(d, q, a, level, cutaway)` — memoization in exterior.rs removes the repeated parse/decode work here. No behavior change; keep `vessels` cache-reset logic intact.

**(3) Compute buffer setup in `Gpu::new`** — route binding source for D-11:
```rust
let compute = compute.then(|| {
    let seg = buffer(d, &blood.segments.geometry, BufferUsages::STORAGE);
    let routes = buffer(d, &blood.segments.routes, BufferUsages::STORAGE);
    // shader = frame.wgsl + flow.wgsl concatenated; entry "advance"
    // bind group: 0=frame, 1=seg, 2=instances, 3=routes
});
```
Route-table change swaps the `routes` buffer for the table buffer; binding indices stay 0-3.

**Parity gate pattern** (`assert_parity`, :524, `#[cfg(test)]`):
```rust
// copy_buffer_to_buffer instances -> map-read buffer; per-cell compare:
assert!(c.center().distance(reference.center()) < 0.001);
assert!((c.data[0] - reference.data[0]).abs() < 0.001);
```
Called from capture.rs (:272 area) after every GPU readback — the D-08 correctness gate for tracer/layout changes.

---

### `app/src/exterior.rs` (asset service, file-I/O + transform) — D-01(c), D-13 memoization

**Analog:** itself. No memoization pattern exists in the repo — new pattern is std `OnceLock` (safe, D-04). Deterministic inputs make caching sound:
```rust
const CUTAWAY: &[u8] = include_bytes!("../assets/cutaway.glb");
const HEART: &[u8] = include_bytes!("../assets/human-heart.glb");

fn parse(bytes: &'static [u8]) -> (gltf::Document, &'static [u8]) {
    let glb = gltf::Glb::from_slice(bytes).expect("embedded heart GLB");
    let std::borrow::Cow::Borrowed(bin) = glb.bin.unwrap() else { unreachable!() };
    let doc = gltf::Document::from_json(gltf::json::deserialize::from_slice(&glb.json).unwrap()).unwrap();
    (doc, bin)
}
fn decode(doc: &gltf::Document, bin: &[u8], section: bool) -> Mesh { ... }  // :54, .collect() without reserve (low priority)
fn maps(doc: &gltf::Document, bin: &'static [u8]) -> [&'static [u8]; 3] { ... }
pub fn load(d, q, a, level, section) -> (Mesh, [TextureView; 3]) { ... }    // :86; JPEG decode :139, write_texture :157
```
Memoize per static asset (`OnceLock` keyed by asset/section/realism) so `Model::new` rebuilds reuse decoded meshes/textures instead of re-parsing. Assets are `&'static [u8]` — cacheable without lifetime games.

**Test-preservation constraint (D-05):** existing tests `full_detail_asset` and `cutaway_assets` call `parse`/`decode`/`maps` directly and assert exact counts (800,000×3 indices, 799,999 / 55,999 triangles, JPEG magic bytes) — memoization must not change their behavior; tests stay byte-identical, only additive.

---### `anatomy/src/lib.rs` (utility, transform) — MEM-01 (atlas_build path)

**Analog:** itself. `smooth()` (:223-239) builds each vessel path with `vec![]` + push, no reserve:
```rust
fn smooth(nodes: &[Vec3]) -> Vec<Vec3> {
    let Some(&last) = nodes.last() else { return Vec::new(); };
    let mut pts = vec![];
    for i in 0..nodes.len() - 1 {
        ...
        let count = (a.distance(b) * 2.5).ceil().clamp(5., 30.) as usize;
        for j in 0..count { pts.push(...); }
    }
    pts.push(last);
    pts
}
```
Safe fix: pre-pass summing `clamp(dist*2.5, 5, 30)` per segment → `Vec::with_capacity(total + 1)`. Existing test `smooth_short_paths` (:242-247) pins empty/single-point/endpoint behavior — keep it green (additive tests only).

### `anatomy/src/mesh.rs` (builder, transform) — MEM-01 (mesh_vessels path, 27.891 ms bench)

**Analog:** itself. Push-heavy loops without reserve:
```rust
// surface() :40-49 — grid (nx+1)*(ny+1) vertices, 6 indices per quad cell
self.vertices.push(Vertex { ... });
if i * j > 0 { self.indices.extend([h - 1, h, k, k, k - 1, h - 1]); }
// tube() :147-162 — ring vertices per step, 6 indices per ring segment
self.vertices.push(Vertex { ... });
if i > 0 && j < n { self.indices.extend([a - d, b - d, b, b, a, a - d]); }
```
Estimates: surface = grid size known upfront (`[96, 72]` etc.); tube = steps × ring vertices, 6-per-ring-segment indices (ring = n + realistic seam duplicate). `network_mesh` (:173-184) loops parts calling `tube` — reserve per tube from `p.points.len()` and the detail/realistic ring count (tube's `n` selection logic at :147 area must be mirrored in the estimate).

### `anatomy/src/network.rs` (builder, transform) — LOW priority, only if measured

**Analog:** itself. Frequent small `Vec` clones in branch building: `supply` :123 (`let mut next = b.clone()`), `drain` :131, pair fn :158, fan :190 (`let mut ids = b.out.clone()`), :541-553. RESEARCH rates clone-elision/Cow as marginal — measure before committing (D-05 anti-blind-rewrite).

---

### `simulation/benches/parallel_advance.rs` (NEW bench, D-12 measure-first microbench)

**Analog:** `simulation/benches/cpu_particles.rs` — copy the whole-file harness shape:
```rust
//! Criterion bench of 600 CPU frames of Cell::advance over all seeds (D-02 hot path).
use anatomy::Atlas;
use criterion::{Criterion, criterion_group, criterion_main};
use simulation::Sim;
use simulation::blood::Blood;
use std::hint::black_box;

#[path = "common.rs"]
#[allow(dead_code)]
mod common;

fn bench(c: &mut Criterion) {
    let atlas = black_box(Atlas::build());
    let blood = black_box(Blood::new(&atlas));
    let mut cells = blood.seeds.clone();
    let sampler = common::ResidentSampler::default();
    let mut group = c.benchmark_group("cpu_particles");
    sampler.start();
    group.bench_function("600_frames", |b| {
        b.iter(|| {
            for _ in 0..common::PARTICLE_FRAMES {
                let mut sim = Sim::default();
                let flow = sim.tick(common::TICK_DT);
                for cell in &mut cells { cell.advance(&blood.segments, flow); }
            }
            black_box(cells.as_ptr())
        });
    });
    sampler.stop();
    group.finish();
    println!("Cells: {}", cells.len());
    println!("Resident sampler max: {} KiB", sampler.max_kib());
    common::print_peak_rss();
}
criterion_group!(benches, bench);
criterion_main!(benches);
```
Rules: reuse `common::PARTICLE_FRAMES` (600) / `TICK_DT` (1/60) unchanged (D-02 comparability); register the new bench with `[[bench]] name = ... harness = false` in `simulation/Cargo.toml` (pattern: existing blood_init/cpu_particles entries); std-only parallelism — closest in-repo parallel pattern is `common.rs` `ResidentSampler` (`thread::spawn` + `Arc<AtomicBool/AtomicU64>`); scoped threads for chunked advance, cells independent, `segments` shared immutable. Adopt only if the bench improves materially (D-12); rayon NOT adopted (D-15).

---

### `simulation/tests/tracer.rs` (NEW test file) — D-01(d) drift enforcement

**Analog:** `simulation/tests/model.rs` (assert style, `Atlas::build()` + `Blood::new` fixtures) + RESEARCH Code Examples. Two tests, no Vulkan, no unsafe:

```rust
// 1. Constant-sync: parse flow.wgsl as text, assert shared literals match Rust.
#[test]
fn wgsl_matches_rust_constants() {
    let wgsl = include_str!("../../app/src/flow.wgsl");
    assert!(wgsl.contains("clamp(s.start.w*0.26,0.055,0.19)")); // ≡ blood.rs pos expr
    assert!(wgsl.contains("@workgroup_size(64)"));               // ≡ dispatch div_ceil(64)
    // plus stride 137 / 0.68 / 0.618034 / 38 / 26 as shared literals
}
// 2. Cell::advance edge cases on synthetic Segments:
//    gate rate<=0 breaks; wrap k>=end -> first; dt across short segments;
//    closed route returns to first.
```
Note: `include_str!("../../app/src/flow.wgsl")` crosses crate boundaries (simulation → app shader text) — acceptable read-only test dependency, no FFI/unsafe; alternatively place the test in `app` if cross-crate include is unwanted. Keep `simulation/tests/model.rs` byte-identical (D-03): new file, additive only.

---### `Cargo.toml` (workspace config) — D-07 release-profile evaluation, D-06/D-15 dependency audit

**Analog:** itself. Current state (verified): only `[profile.dev] debug=0`; NO `[profile.release]` override; stock rustc defaults confirmed empirically (`-C opt-level=3 -C embed-bitcode=no`, no CGU/LTO flags).
```toml
[workspace]
members = ["app", "anatomy", "simulation"]
default-members = ["app"]
resolver = "3"

[workspace.dependencies]
glam = "0.30"
bytemuck = {version="1", features=["derive"]}
tracing = "0.1"
tracing-subscriber = {version="0.3", features=["env-filter"]}

[profile.dev]
debug=0
```
Levers to evaluate (measure each, keep only justified — D-07): `lto = "thin"` vs `lto = true`, `codegen-units = 1/2/4`, `strip = true` (D-14: ENABLE, but report BOTH stripped and unstripped sizes; baseline 79,855,568 B was "not stripped"). Honest caveat in every justification: ~76 MiB of the binary is `include_bytes!` GLB/JPEG data unaffected by codegen (Pitfall 4). Clean-build protocol mirrors baseline §6 (`cargo clean` first; baseline 60.55 s). Hidden global factor to record, NOT alter: `~/.cargo/config.toml` rustflags `target-cpu=native`, `code-model=small` (D-17). Dependency side: zero unused direct deps (audit table); any addition (rayon) needs written justification + checkpoint (D-06/D-15); Cargo.lock committed, `--locked` everywhere.

### Dependency audit doc (NEW, DEP-01 deliverable)

**Analog:** RESEARCH.md §Dependency Audit — the grep-evidence table (gltf/image/wgpu/eframe/glam/bytemuck/tracing/criterion/pollster/png/winit/objc2 with use-site line refs; verdict Keep for all; zero unused direct deps; Cargo.lock 371 packages). Deliverable = the audit document itself with justification text; suggested location: phase directory or `.planning/` (planner's choice). SAFETY-01 grep gate whitelists exactly `app/src/ui/mobile.rs:19` and `app/src/lib.rs:63` (D-16) — document both in the audit; zero new unsafe introduced.

---

## Shared Patterns (cross-cutting)

### Measurement harness (all bench work)
**Source:** `simulation/benches/common.rs` (and `anatomy/benches/common.rs` — deliberate ~30-line duplication to keep crates independent; copy the per-crate version, never add a cross-crate dev-dep).
**Apply to:** parallel_advance microbench, before/after runs of all 4 bench targets.
```rust
pub const PARTICLE_FRAMES: usize = 600;
pub const TICK_DT: f32 = 1.0 / 60.0;   // workload constants — UNCHANGED for comparability (D-02)
// ResidentSampler: thread::spawn + Arc<AtomicBool/AtomicU64>, ~10 ms statm sampling
// peak_rss_kib(): VmHWM from /proc/self/status; print_peak_rss(): "Peak RSS (VmHWM): {n} kB" or N/A
```
Full statistical runs only (100 samples) — smoke medians are not comparable (Phase 1: 6.68 vs 5.75 ms). Sequential isolation; no capture tests during bench runs (D-08).

### GPU/CPU parity gate (all tracer/layout changes)
**Source:** `app/src/renderer.rs` `assert_parity` (:524) + `app/src/capture.rs` (:272 call site, tolerance 0.001).
**Apply to:** route-table restructuring, CPU-fallback changes, any blood.rs/flow.wgsl edit. Run `cargo test --locked capture -- --ignored` sequentially after physics/render groups; capture stdout gitignored under `target/`, commit only transcribed numbers.

### Reserve estimation discipline (all allocation-reduction commits)
**Source:** RESEARCH Pitfall 5 + `blood.rs:93` filter logic.
**Apply to:** blood.rs, lib.rs `smooth()`, mesh.rs `tube()`/`surface()`.
Estimates must use the SAME filtering/selection logic as the build loops (length<0.00001 skip; detail/realistic ring counts); verify via bench latency change + VmHWM (over-reserve raises peak RSS — watch MEM-02).

### Zero-unsafe + verification gates (every commit group)
**Source:** AGENTS.md + D-04/D-10/D-16.
```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
grep -rn 'unsafe' --include='*.rs' app anatomy simulation   # only mobile.rs:19, lib.rs:63
```
Bench code must pass clippy `--all-targets`; `default-members=["app"]` → always pass `--workspace`.

### Shader prelude rule
**Source:** AGENTS.md + `Gpu::new` (renderer.rs): `concat!(include_str!("frame.wgsl"), include_str!("scene.wgsl"))` and `concat!(include_str!("frame.wgsl"), include_str!("flow.wgsl"))`.
**Apply to:** flow.wgsl edits — anything in frame.wgsl is already available; edits affect BOTH passes.

### Physiology invariant
**Source:** MODEL.md + `simulation/tests/model.rs` (5.04 L/min, 120/80 mmHg) + `simulation/examples/performance.rs` — all byte-identical (D-03). No plan task may touch `Params`, formulas, or these files.

## No Analog Found (use RESEARCH.md patterns)

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| route-table layout in `blood.rs` + `flow.wgsl` + `renderer.rs` | model/kernel | batch + streaming | New data layout (per-route-pair base/len, ~10 KB); RESEARCH §Route indirection restructuring + Code Examples sketch is the pattern source; gated by capture parity, `git revert` on failure (D-11) |
| `OnceLock` memoization in `exterior.rs` | service | file-I/O | No caching pattern exists in repo; RESEARCH option 1 (memoize per static asset) is the pattern source; pure win, no behavior change (D-13) |
| std::thread chunked parallel advance | utility | batch | Closest in-repo parallel pattern is `common.rs` ResidentSampler (`thread::spawn` + Arc atomics); measure-first microbench decides adoption (D-12); rayon rejected (D-15) |

## Metadata

**Analog search scope:** simulation/src, simulation/benches, simulation/tests, simulation/examples, app/src (renderer.rs, flow.wgsl, exterior.rs, capture.rs, ui/mod.rs), anatomy/src (lib.rs, mesh.rs, network.rs), anatomy/benches, anatomy/examples, workspace + member Cargo.toml files.
**Files scanned:** 18 (all ≤ 640 lines; full or targeted reads; no re-reads).
**Pattern extraction date:** 2026-12-16 (HEAD fd6e630).