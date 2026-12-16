# Phase 5: Runtime Memory Optimization (v1.1) — Pattern Map

**Mapped:** 2026-12-16
**Files analyzed:** 6 target areas (exterior.rs caches, renderer.rs Gpu state, ui/mod.rs mode state, startup path lib.rs/main.rs, instrumentation surface, test/bench compatibility surface)
**Analogs found:** 9 / 9 planned change areas have at least one analog; 2 areas are structurally NEW (the eviction primitive itself; stage-marker tracing inside renderer.rs/exterior.rs)

Source read fully this session: `app/src/exterior.rs` (290 ln), `app/src/renderer.rs` (576 ln), `app/src/ui/mod.rs` (513 ln), `app/src/ui/viewport.rs` (targeted), `app/src/lib.rs`, `app/src/main.rs`, `app/src/capture.rs`, `app/src/realism.rs`, `app/benches/asset_decode.rs`, `anatomy/src/terms.rs`, `anatomy/src/mesh.rs` (targeted), `simulation/src/blood.rs` (targeted), `app/src/config.rs` (targeted).

## Mapping Table — planned change → closest analog → verdict

| # | Planned change (T1–T3 + plumbing) | Closest analog (file:line) | Verdict |
|---|---|---|---|
| 1a | T1 evictable pixel cache as **static keyed table** | `anatomy/src/terms.rs:9-30` `LazyLock<HashMap<&str, VesselTerm>>` | **ADAPT** — keyed static lazy-map shape exists; eviction primitive does NOT (LazyLock cannot evict; zero RwLock/Mutex in repo) |
| 1b | T1 evictable pixel cache as **`Gpu` instance field** (lock-free) | `app/src/renderer.rs:193` `vessels: [Option<Geometry>; 2]` + `renderer.rs:400-412` model-identity eviction | **REUSE** — strongest in-codebase evictable-keyed-table pattern: Option slot, build-on-first-use, `take()` on key change, render-thread only, no locks |
| 1c | Variant key for the cache | `renderer.rs:127-128` `Model { cutaway, level }` + `renderer.rs:400` identity compare | **REUSE** — key `(Realism, bool cutaway)` already exists as Model identity; do not invent a new key |
| 2a | T2 upload-then-drop discipline | `renderer.rs:23-29` `buffer<T: Pod>` + `renderer.rs:37-46` `Geometry::new` (consumes `Mesh` by value) | **REUSE (verify only)** — the duplicate is already transient; `mesh_clone` (`exterior.rs:103-108`) is the sole copy, dropped after upload |
| 2b | T2 mesh-cache eviction (optional variant) | same as 1a/1b | **ADAPT/REUSE** — same evictable-table pattern; research allows keeping mesh `OnceLock`s (small) |
| 3a | T3 staged startup decode sequencing | `exterior.rs:181-241` `load()` + `exterior.rs:239` `array::from_fn(|i| upload_texture(...))`; lazy first model at `renderer.rs:400-412` | **REUSE (verify only)** — decode→upload is already sequential per texture; no pre-build at startup (D-13 honored) |
| 3b | T3 stage-marker instrumentation | `ui/mod.rs:130,158,160,231` `debug!`/`info!` with structured fields | **ADAPT** — tracing convention exists but only in ui/lib/main; renderer.rs and exterior.rs have ZERO tracing today → additive new lines |
| 3c | T3 RSS sampler (`PULSE_MEM_BENCH`) | `app/benches/asset_decode.rs:14-24` `peak_rss_kib()` + env-gate idiom `capture.rs:8,11,33,36,43`, `config.rs:39` | **ADAPT** — /proc parse pattern exists (reads VmHWM — must switch to VmRSS per Pitfall 2); env gate idiom is exact |
| 4 | Mode-switching plumbing for cache keying | `ui/mod.rs:102,208-234,236-238` + `ui/viewport.rs:130-142,152-161` + `renderer.rs:399-400` | **REUSE (no change needed)** — variant already propagates per-frame via `Frame.view[0]`/`options[1]`/`Draw.realism`; cache keys on `(Realism, cutaway)`, NOT mode |
| 5 | Test/bench compatibility | `exterior.rs:176-179` `decode_path()` + `asset_decode.rs:26-33` (constant `Indices: 2,400,000`) + `exterior.rs:243-289` unit tests + `capture.rs:84-126` screen/realism matrix | **REUSE (keep intact)** — `HEART_FULL`/`heart_full()` must stay byte-identical; capture visits all variants sequentially in one process |

## Area T1 — Evictable pixel cache (TOP lever)

**Target:** `app/src/exterior.rs:98-101` — the four pixel `OnceLock`s:

```rust
static HIGH_HEART_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new();   // :98
static HIGH_CUTAWAY_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new(); // :99
static CUT_MEDIUM_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new();   // :100
static OVERVIEW_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new();     // :101
```

Populated at `exterior.rs:213,217,221,230` via `get_or_init`; consumed as `&[RgbaImage]` slices at `:239` (`upload_texture` per element). `OnceLock` can never be cleared — the structural root of retention (research Pitfall 4).

### Analog A — instance-keyed Option table, lock-free (REUSE — preferred shape)

**Source:** `app/src/renderer.rs` — `Gpu.vessels` + model-identity eviction. This is the only evictable-cache pattern that exists in the codebase:

```rust
// renderer.rs:193 — keyed Option slots, built on first use
vessels: [Option<Geometry>; 2],
// renderer.rs:400-412 — evict/rebuild on variant-key change, in Draw::prepare
let cutaway = self.frame.options[1] > 0.;
if g.model.as_ref().map(|m| (m.level, m.cutaway)) != Some((self.realism, cutaway)) {
    if let Some(previous) = g.model.take()
        && (previous.level == Realism::High) != (self.realism == Realism::High)
    {
        g.vessels = [None, None];          // explicit eviction of derived state
    }
    g.model = Some(Model::new(d, q, &g.frame, &g.bindings, &g.atlas, self.realism, cutaway));
}
// renderer.rs:417-424 — lazy build keyed by detail index
g.vessels[usize::from(self.detail)].get_or_insert_with(|| { ... Geometry::new(d, mesh) });
```

**Why it fits:** `Gpu` is created once (`ui/mod.rs:150`), lives in `callback_resources`, and `Draw::prepare` holds `res.get_mut::<Gpu>()` (`renderer.rs:399`) — single render thread, no locks, eviction by `take()`/reset on key change. A pixel table on `Gpu` (e.g. `pixels: Option<(Realism, bool, [RgbaImage; 3])>` or a 4-slot table keyed like `vessels`) would copy this shape exactly. **Caveat:** `exterior::load()` is a free function (`exterior.rs:181`) called from `Model::new` (`renderer.rs:145`); hosting the cache on `Gpu` means threading the table through `Model::new`/`load` as a parameter — signature change, but `decode_path()` (bench entry) stays untouched.

### Analog B — static keyed lazy map (ADAPT — only if caches stay `static`)

**Source:** `anatomy/src/terms.rs:9-30`:

```rust
static TERMS: LazyLock<HashMap<&str, VesselTerm>> = LazyLock::new(|| { ...collect... });
TERMS.get(key)
```

Same static-keyed-map shape, but `LazyLock` is init-once with NO eviction — so this analog must be adapted to `RwLock`/`Mutex` (e.g. `static PIXELS: RwLock<Option<PixelSet>>` or a small `Mutex<HashMap<(Realism, bool), [RgbaImage; 3]>>`). **Evidence this is genuinely new:** `grep` across the whole workspace shows zero `RwLock`/`Mutex` usage — the only sync primitives in the repo are `OnceLock` (exterior.rs:5,94-101) and `LazyLock` (terms.rs:10). There is no existing RwLock idiom to copy; the planner must pick one and justify it (safe-Rust D-04 allows std sync primitives).

### The variant key — REUSE, already exists

`Model` already stores the identity pair (`renderer.rs:127-128`): `struct Model { cutaway: bool, level: Realism, ... }`, and `Draw::prepare` compares exactly `(level, cutaway)` (`renderer.rs:400`). The evictable cache MUST key on `(Realism, bool cutaway)` — the same pair — not on UI mode (see Area 4: modes 0 and 2 both yield `cutaway == false`, hence the same pixel set).

**Pitfall (lock ordering / guard lifetime):** if the static-RwLock route is chosen, never hold the guard across `upload_texture`/`q.write_texture` calls (`exterior.rs:116-140`) — clone the slice reference out or decode outside the guard. With the `Gpu`-instance route there is no lock at all (preferred; matches `vessels` precedent).

## Area T2 — Mesh cache trimming / upload-then-drop discipline

**Target:** `app/src/exterior.rs:94-97` — four mesh `OnceLock`s (`HEART_FULL`, `CUTAWAY_FULL`, `CUTAWAY_MEDIUM`, `OVERVIEW_MESH`), ≈80 MiB if all variants visited.

### Upload-then-drop — REUSE (verified, already correct)

The transient duplicate already follows the drop-after-upload discipline; do NOT add a second retained copy (research T2 warning):

```rust
// renderer.rs:23-29 — GPU upload from CPU slices via bytemuck
fn buffer<T: Pod>(d: &Device, data: &[T], usage: BufferUsages) -> Buffer {
    d.create_buffer_init(&util::BufferInitDescriptor {
        label: None, contents: bytemuck::cast_slice(data), usage,
    })
}
// renderer.rs:37-46 — Geometry::new CONSUMES the Mesh by value; the cloned Vecs
// drop when `m` goes out of scope after create_buffer_init
fn new(d: &Device, m: Mesh) -> Self {
    Self { v: buffer(d, &m.vertices, BufferUsages::VERTEX),
           i: buffer(d, &m.indices, BufferUsages::INDEX), count: m.indices.len() as u32 }
}
// exterior.rs:103-108 — the ONLY duplicate: cache hit reconstructs the two Vecs
fn mesh_clone(m: &Mesh) -> Mesh { Mesh { vertices: m.vertices.clone(), indices: m.indices.clone() } }
```

`load()` returns the cloned `Mesh` by value → `Model::new` (`renderer.rs:145`) hands it to `Geometry::new` → dropped. Verified: the clone is startup/rebuild transient, NOT steady-state.

### Mesh eviction (if chosen) — same evictable-table pattern as T1

Analog A/B above apply. Research explicitly allows keeping mesh `OnceLock`s (10× smaller than pixels) and instead just preserving the clone discipline. **Hard constraint:** `HEART_FULL` + `heart_full()` (`exterior.rs:94,145-150`) and `decode_path()` (`exterior.rs:176-179`) must stay intact — the `asset_decode` bench prints the parity constant `Indices: 2,400,000` (`asset_decode.rs:31-32`) and `decode_path` is "the SAME entry point before/after" (bench doc comment, `asset_decode.rs:2-5`). Evicting only the PIXEL caches (or adding an eviction layer around mesh slots while `heart_full()` keeps its `OnceLock`) preserves bench parity.

**Convention note:** `Mesh` is not `Clone` (exterior.rs:91-93 comment) — any cache-hit path must go through `mesh_clone` (memcpy reconstruct), never derive a `Mesh` from a borrow.

## Area T3 — Staged startup decode (startup path)

### Startup sequencing — REUSE (already lazy/staged; D-13 "no pre-build")

Order today (`main.rs:5-20` → `ui/mod.rs:122-190`):

1. `main.rs:6-9` — `AppConfig::from_desktop()`, `locale::init`, `theme::init`, `init_logging`, then `tracing::info!(version = ..., verbose = ..., "Pulse Atlas starting")` (main.rs:9-13).
2. `ui/mod.rs:129-130` — `Arc::new(an::Atlas::build())` + `debug!(parts = anatomy.parts.len(), "built procedural anatomy")`.
3. `ui/mod.rs:139` — `Arc::new(Blood::new(&anatomy))` (~5 MB).
4. `ui/mod.rs:150` — `Gpu::new(...)` (shader compile + eager procedural meshes + buffers; `renderer.rs:211-377`).
5. `ui/mod.rs:159-160` — `Realism::load(software)` + `debug!(realism = %realism.name(), "graphics quality")`.
6. `ui/mod.rs:161` — `apply_style(ctx)` (fonts, `ui/mod.rs:82-88`).
7. **Asset decode is NOT in startup** — first `Model::new` happens lazily inside `Draw::prepare` on the first frame (`renderer.rs:400-412`). This is the existing lazy/staged loading pattern; T3 must preserve it (research: defer variants until first used — already true via `get_or_init`).

### Sequential decode→upload per texture — REUSE (verify wgpu staging, don't restructure)

```rust
// exterior.rs:239 — already sequential per texture
let textures: [TextureView; 3] = std::array::from_fn(|i| upload_texture(d, q, &pixels[i]));
// exterior.rs:110-114 — the decode intermediate: load_from_memory_with_format + into_rgba8
fn decode_jpeg(jpeg: &[u8]) -> RgbaImage {
    image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).unwrap().into_rgba8()
}
```

`into_rgba8()` allocates a second 64 MiB buffer while the RGB original is still alive (~128 MiB transient per 4096² texture — research A6). The ordering lever for T3 is: ensure intermediates drop between the three textures (scope discipline around `decode_jpeg` calls) — the code shape already supports it; what is NOT safely removable without measurement is wgpu's internal staging lifetime (`q.write_texture`, `exterior.rs:130-138`) — measure first (§6 item 4).

### Stage markers — ADAPT (tracing convention exists; renderer/exterior have none today)

Existing convention (`ui/mod.rs` only file with tracing in app internals):

```rust
debug!(parts = anatomy.parts.len(), "built procedural anatomy");        // ui/mod.rs:130
info!(compute, %tracer_backend, "particle tracer backend");             // ui/mod.rs:158
debug!(realism = %realism.name(), "graphics quality");                  // ui/mod.rs:160
debug!(mode, "view mode changed");                                     // ui/mod.rs:231
debug!(realism = %level.name(), "graphics quality changed");            // ui/mod.rs:361
```

Rules visible in these lines: `debug!` for state changes, `info!` for backend/startup facts; structured fields (`key = value`, `%` for Display, `?` for Debug); lowercase snake_case static message strings; subscriber configured `with_target(false)` (`lib.rs:36-40`). Additive markers at `renderer.rs:211` (Gpu::new end), `renderer.rs:406` (first Model::new), `renderer.rs:417` (first vessel build), first steady `update()` — all NEW lines following this exact style. `exterior.rs` and `renderer.rs` currently import no tracing at all — new `use tracing::{debug, info};` lines must follow `ui/mod.rs:8` import style.

### RSS sampler — ADAPT from the bench's /proc parser

```rust
// app/benches/asset_decode.rs:14-24 — existing /proc parse pattern (reads VmHWM)
fn peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") { ... }
    }
}
```

Adapt: strip-prefix `"VmRSS:"` instead of `"VmHWM:"` (Pitfall 2 — VmHWM is monotonic, useless per-stage). Env-gate idiom to copy exactly:

```rust
// capture.rs:8,11 / config.rs:39 — the repo's env-gate conventions
if std::env::var_os("PULSE_TEST_GREEK").is_some() { ... }
cpu_particles: std::env::var_os("PULSE_CPU").is_none(),
let phone = std::env::var("PULSE_PHONE").ok();
```

So `PULSE_MEM_BENCH=1` → `std::env::var_os("PULSE_MEM_BENCH").is_some()`, off by default. cfg(unix) gate for the sampler thread is new but consistent with the `cfg!(target_os = ...)` style in lib.rs:26,60 and main.rs:17.

## Area 4 — Mode-switching plumbing (how variant changes reach the cache)

**Verdict: REUSE — no new plumbing needed.** The variant identity already propagates per-frame; the evictable cache just has to key on it.

Propagation chain (file:line):

1. UI state: `Atlas.mode: usize` (`ui/mod.rs:102`), changed via `Atlas::switch(mode)` (`ui/mod.rs:208-234`, logs `debug!(mode, "view mode changed")` at :231) and `Atlas::focus(id)` (`ui/mod.rs:246-274`, auto-selects mode 1 for chambers `id < 8`).
2. Cutaway derivation: `imported_section()` = `self.mode == 1 && self.realism != Realism::Low` (`ui/mod.rs:236-238`). **Mode alone is NOT the variant key** — modes 0 (Anatomy) and 2 (Microscopy) both produce `cutaway == false` and therefore share the same pixel/mesh set.
3. Frame encoding: `ui/viewport.rs:125-142` — `Frame { view: [self.mode as f32, ...], options: [diameter, self.imported_section() as u8 as f32, ...] }`.
4. Renderer read: `renderer.rs:399` — `let cutaway = self.frame.options[1] > 0.;`
5. Rebuild trigger: `renderer.rs:400` — identity compare `(m.level, m.cutaway) != Some((self.realism, cutaway))` → `Model::new` rebuild (which calls `exterior::load`, `renderer.rs:145`).
6. Realism changes: settings window mutates `self.realism` directly (`ui/mod.rs:354-368`, logs `debug!(realism = %level.name(), "graphics quality changed")` at :361, persists via `Realism::save`, `realism.rs:35-37`) → picked up by `Draw.realism` on the next frame (`ui/viewport.rs:153`).

**Consequence for T1:** eviction point = inside `Draw::prepare` at the existing identity-check (`renderer.rs:400-412`) — exactly where `g.vessels = [None, None]` already evicts derived state on High↔non-High transitions (`renderer.rs:401-404`). The pixel table eviction should mirror that `take()`-on-key-change shape. If the cache stays in `exterior.rs` statics, the eviction trigger still fires from `prepare` (or `load()` itself detects the key change — `load` already receives `(level, section)`, `exterior.rs:181-186`).

**Existing eviction precedent to copy (renderer.rs:401-404):**

```rust
if let Some(previous) = g.model.take()
    && (previous.level == Realism::High) != (self.realism == Realism::High)
{
    g.vessels = [None, None];
}
```

Note it evicts only on High↔non-High (vessel geometry differs), while `Model` rebuilds on ANY key change. Pixel eviction should fire on ANY `(level, cutaway)` change (that's the whole point — active-variant-only), which is a deliberate difference from the vessels precedent.

## Area 5 — Test/bench analogs the cache restructure must keep compatible

| Surface | file:line | What must stay true |
|---|---|---|
| Bench entry point | `exterior.rs:176-179` `pub fn decode_path()`; `asset_decode.rs:26-33` | `HEART_FULL`/`heart_full()` untouched; printed constant `Indices: 2,400,000` identical before/after ("same entry, same printed constant", asset_decode.rs:2-5) |
| Bench RSS print | `asset_decode.rs:14-24,34-38` | `peak_rss_kib()` (VmHWM) — keep working; if the pixel cache moves, this bench's RSS figure changes legitimately (it only exercises `decode_path`, which stays `OnceLock`) |
| Unit tests | `exterior.rs:243-257` `full_detail_asset` (asserts `mesh.indices.len() == 800_000 * 3`, JPEG magic bytes), `exterior.rs:259-289` `cutaway_assets` (799,999 / 55,999 tris) | parse/decode outputs byte-identical — eviction changes retention, never decode results |
| Capture matrix | `capture.rs:84-102` desktop screens; `capture.rs:122-126` forces realism per screen (0..5 High, 6/10 Medium, rest Low) | One capture run visits High-heart, High-section (via "heart"/"exterior" screens), Medium, Low sequentially in ONE process — today both High pixel sets coexist (384 MiB); with eviction only the active one is retained. Pixels are byte-identical → PNGs must be unchanged; treat capture PNGs as a verification artifact, not just the particle parity gate |
| Parity gate | `renderer.rs:529-548` `assert_parity`; `capture.rs:272` | PARTICLE-only at 0.001 — will NOT catch texture changes (Pitfall 1). For T1–T3 (pixel-identical) the gate should pass trivially; any PNG delta means the restructure changed decode behavior → investigate |
| Mode checks | `ui/mod.rs:466-497` `check_mode`/`check_mobile` (cfg(test)); `capture.rs:278-279` | Mode plumbing untouched by cache work — these must stay green |
| Physiology contract | `simulation/tests/model.rs` (5.04 L/min, 120/80 mmHg); MODEL.md | Out of scope for cache work; `git diff HEAD -- MODEL.md simulation/tests/model.rs` must stay empty (RAM-03) |
| Cache-size introspection | `simulation/src/blood.rs:54-59` `storage_bytes()` (deterministic len-based size sum) | ADAPT this pattern for a retained-cache-bytes helper (research §5 item 4): e.g. `exterior::retained_bytes()` summing populated slots × sizes, logged at steady state — answers "did both High variants coexist?" |

## Shared Patterns (conventions the planner must enforce)

### 1. Static-cache idiom (current state being replaced)
**Source:** `exterior.rs:5,91-101,145-170`
```rust
use std::sync::OnceLock;
// ---- Memoized decode results (D-13: memoization ONLY — no pre-build, no
// background thread). ... GPU upload (q.write_texture) stays per-call —
// caching covers PARSE/DECODE work.
static HEART_FULL: OnceLock<(Mesh, [&'static [u8]; 3])> = OnceLock::new();
fn heart_full() -> &'static (Mesh, [&'static [u8]; 3]) {
    HEART_FULL.get_or_init(|| { let (doc, bin) = parse(HEART); (decode(&doc, bin, false), maps(&doc, bin)) })
}
```
New evictable state must keep the accessor-function shape (private `fn xxx() -> &T` / owned return) and the explanatory doc comment style; only the storage primitive changes. Inputs are `&'static [u8]` consts (`exterior.rs:8-9`), so no lifetime games — preserve that property.

### 2. Keyed-table / lazy-init idiom (closest structural analogs)
- Lock-free instance table: `renderer.rs:193` (`vessels: [Option<Geometry>; 2]`) + `get_or_insert_with` (`renderer.rs:417`) + `take()` eviction (`renderer.rs:401-404`).
- Static keyed map: `terms.rs:10` (`LazyLock<HashMap<...>>`, read-only).
- There is NO `RwLock`/`Mutex` anywhere in the workspace — if the planner keeps statics, the lock choice is new and must be justified (safe-Rust D-04 permits std sync).

### 3. GPU-upload-from-CPU idiom
**Source:** `renderer.rs:23-29` (`buffer<T: Pod>` + `create_buffer_init` + `bytemuck::cast_slice`), `exterior.rs:116-140` (`d.create_texture` + `q.write_texture` + `create_view`), `renderer.rs:37-46` (`Geometry::new` consumes `Mesh` by value). Drop-after-upload lives naturally here: values are consumed by the upload functions. Any T3 ordering change must keep `usage` flags and `TexelCopyBufferLayout` (`bytes_per_row: Some(width * 4)`) intact — capture gate depends on identical textures.

### 4. Tracing convention
**Source:** `ui/mod.rs:130,158,160,231,361` + `lib.rs:31-40` (subscriber: `EnvFilter`, default `"warn,pulse_atlas=info"`, `with_target(false)`, `RUST_LOG` override).
Rules: `debug!` for state transitions, `info!` for backend/startup facts; structured fields; `%`/`?` formatting; lowercase snake_case messages. renderer.rs/exterior.rs import nothing today — new imports follow `use tracing::{debug, info};` style.

### 5. Env-gate convention
**Source:** `capture.rs:8,11,33,36,43,104`, `config.rs:39`.
`var_os(...).is_some()` / `.is_none()` for boolean flags, `var(...).ok()` for values. New `PULSE_MEM_BENCH` gate copies this exactly; off by default.

### 6. Error-handling convention
**Source:** `exterior.rs:47-56` (`parse`: `.expect("embedded heart GLB")`, `unreachable!()` on non-Borrowed bin), `decode_jpeg` `.unwrap()`, UI persistence failures surfaced as `save_failed` + `warn!(%error, "... not persisted")` (`ui/mod.rs:318-322,358-363`). No error propagation in decode paths — embedded assets are assumed valid. Cache restructure should NOT introduce new error types; keep `.unwrap()`/`.expect` on asset paths.

### 7. Allocation-discipline convention
**Source:** `mesh.rs:31-34,189-190,220-221` (`reserve_exact` with comments explaining why capacity-only, no realloc growth), `blood.rs:92-97` (pre-pass exact-count comment). Any new cache/vec sizing follows the "exact capacity, comment explains the arithmetic" style.

### 8. Test placement convention
Tests live inline at the bottom of source files (`exterior.rs:243-289`, `renderer.rs:551-575`, `realism.rs:44-64`); capture is `#[ignore = "needs a Vulkan ICD"]` (`capture.rs:6-7`). New cache tests (e.g. eviction behavior, retained-bytes helper) go inline in `exterior.rs` / `renderer.rs` in the same style.

## Pitfalls (from existing code)

1. **No eviction primitive exists.** `OnceLock`/`LazyLock` are init-once irreversible. "Just clear the cache" is impossible; the replacement primitive (RwLock/Mutex or Gpu-instance Option slots) is genuinely new code — no analog to copy verbatim.
2. **Lock ordering / guard lifetime (static route only).** Never hold a cache guard across `upload_texture`/`q.write_texture` (`exterior.rs:116-140`) or across `Geometry::new` uploads; decode/populate outside the guard, clone references out. The Gpu-instance route avoids locks entirely (render-thread only, `res.get_mut::<Gpu>()` at `renderer.rs:399`) — preferred per the `vessels` precedent.
3. **Drop-order vs wgpu device lifetime.** Evicted `RgbaImage`s are CPU-only — safe to drop any time. GPU resources (textures/buffers/bind groups) drop with `Model` via `g.model.take()` inside `prepare` (`renderer.rs:401`) — keep all GPU-resource drops inside render callbacks, never in UI code or a sampler thread. A background RSS-sampler thread must NOT touch `Gpu`/wgpu objects (only `/proc` + tracing).
4. **Bench parity constant.** `HEART_FULL`/`heart_full()`/`decode_path()` must stay byte-identical (`Indices: 2,400,000`, `asset_decode.rs:31-32`); re-run the bench to prove parity after restructure (research Pitfall 4).
5. **Low variant path.** `load()` returns 1×1 blank textures for `Realism::Low` (`exterior.rs:184-200`) — eviction logic must not touch or assume the Low path; Low uses procedural `Mesh::heart(a, false)` + blank views, no pixel caches.
6. **Mode ≠ key.** `cutaway = mode == 1 && realism != Low` (`ui/mod.rs:236-238`); modes 0/2 share the non-cutaway variant. Key on `(Realism, cutaway)` exactly as `Model` identity does (`renderer.rs:127-128,400`) — never on `mode` alone.
7. **Capture runs visit every variant in one process** (`capture.rs:84-126`) — with eviction, coexistence changes but pixels are byte-identical, so PNGs must be unchanged; run sequential, both themes (D-08), never concurrent with physics edits (Pitfall 6).
8. **Parity gate is particle-only** (`renderer.rs:529-548`) — it cannot catch texture regressions; for T1–T3 treat PNG comparison as the real visual check (Pitfall 1).
9. **VmHWM is monotonic** — per-stage breakdown needs VmRSS (Pitfall 2); the bench's `peak_rss_kib` reads VmHWM and must not be reused as-is for staging.
10. **Default realism is High** on this machine (`realism.rs:23-33`: >4 threads → High) — baseline runs must pin/record the realism preference (Pitfall 9); capture forces it per screen (`capture.rs:122-126`).
11. **Android shares `lib.rs`/`exterior.rs`** — any change compiles for the Android cdylib too; no platform-specific behavior (Pitfall 10; D-13 cold-start precedent: eviction is the safe direction, never pre-build).
12. **Unsafe whitelist frozen:** `app/src/ui/mobile.rs:19` + `app/src/lib.rs:63` only (D-04) — cache work needs zero unsafe; std `RwLock`/`Mutex`/`Option` are safe.
13. **Cargo discipline:** `--locked --workspace` on every command (D-09); `Cargo.lock` must not change (no new deps for T1–T3).

## No Analog Found (genuinely new code)

| Item | Role | Data Flow | Reason |
|------|------|-----------|--------|
| Eviction primitive (RwLock/Mutex keyed pixel table) | cache/store | CRUD-with-eviction | Zero RwLock/Mutex in workspace; only OnceLock (exterior.rs) and LazyLock (terms.rs), both non-evictable. Structure analogs exist (vessels slots, terms map); the primitive is new |
| Stage-marker tracing in `renderer.rs`/`exterior.rs` | instrumentation | event-driven (log lines) | These files have no tracing imports today; convention exists only in `ui/mod.rs`/`lib.rs`/`main.rs` — ADAPT the convention, add new lines |
| In-process RSS sampler thread (`PULSE_MEM_BENCH`) | utility | batch (periodic /proc reads) | `/proc` parse analog exists (`asset_decode.rs:14-24`, VmHWM→VmRSS adapt); threaded sampler with cfg(unix) gate is new |
| Retained-cache-bytes helper | utility | transform | ADAPT `blood.rs:54-59` `storage_bytes()` deterministic-size pattern; exterior-side version is new |

## Metadata

**Analog search scope:** `app/src/**`, `anatomy/src/**`, `simulation/src/**`, `app/benches/`, `anatomy/benches/`, `simulation/benches/` (grep for OnceLock/RwLock/Mutex/LazyLock/Cell/UnsafeCell, Arc::, storage_bytes, env gates, tracing macros, reserve_exact)
**Files scanned:** 14 (full or targeted reads listed in header)
**Pattern extraction date:** 2026-12-16 (main HEAD, 8fc0475-era per 05-CONTEXT.md)
**Read-only guarantee:** no source file modified; this PATTERNS.md is the only artifact written.