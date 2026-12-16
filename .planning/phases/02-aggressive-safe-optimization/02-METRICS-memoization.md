# 02-METRICS-memoization.md — D-13 memoization group (Wave 3 / plan 02-03)

**Phase:** 02-aggressive-safe-optimization · **Plan:** 02-03 · **Date:** 2026-12-16
**Requirements:** PERF-02, MEM-01, SAFETY-01, VER-01 · **Decision:** D-13 (memoization ONLY)

## Justification (D-13)

Model/geometry rebuilds inside the render callback (`Draw::prepare -> Model::new -> crate::exterior::load`)
re-parse static embedded assets on every rebuild. D-13 locks **memoization ONLY** — no pre-build
(hurts Android cold start), no background thread (sync complexity per D-09). This group caches the
deterministic parse/decode/maps results and JPEG pixel decodes per static asset behind
`std::sync::OnceLock`, so repeat rebuilds reuse decoded results instead of re-parsing. GPU upload
(`q.write_texture`) stays per-call — caching covers PARSE/DECODE work only. `load()` signature and
GPU-upload behavior are unchanged; `renderer.rs` is NOT modified by this plan.

Safety: caches are `OnceLock` over `&'static [u8]` assets — safe by construction, no lifetime games,
zero new `unsafe` (D-04). `Mesh` is not `Clone`; cache hits reconstruct the two `Vec`s (Copy-element
memcpy) via `mesh_clone`.

## Measured before/after (full statistical Criterion runs — D-02)

Bench: `cargo bench --workspace --locked --bench asset_decode` (DEFAULT statistics, sequential/isolated).
Entry point identical before/after (`pulse_atlas::exterior::decode_path`, full-detail HEART); printed
constant `Indices: 2400000` (800,000×3) MATCHES between runs — comparability confirmed.

| Metric | BEFORE (uncached, HEAD 8238aaf) | AFTER (memoized, HEAD 0d0b51e) | Change |
|---|---|---|---|
| asset_decode median | 17.993 ms [17.975, 18.011] | 2.0428 ms [2.0356, 2.0509] | **−88.6% (≈8.8× faster)** |
| Indices (comparability constant) | 2,400,000 | 2,400,000 | identical |
| Peak RSS (VmHWM) | 63,660 kB | 99,304 kB | **+35,644 kB (cache cost)** |

The CIs do not overlap (before lower 17.975 ≫ after upper 2.0509) — the speedup is well beyond noise.

### Honest RSS tradeoff (must be reported, not hidden)

Memoization trades resident memory for speed: the `OnceLock` caches hold decoded meshes + JPEG pixels
permanently, raising the bench process peak RSS by +35,644 kB (63,660 → 99,304 kB). This is the real
cost of the cache. Net memory reduction for the phase comes from Waves 1–2 (reserve-driven allocation,
run-table route storage); this group is a PERF-02 (runtime) win with an honest MEM cost. On a 32 GB
machine +35 MB is acceptable, and it removes the mid-frame rebuild hitch.

## MEM-01 note + limitation

Cache-hit calls eliminate the per-rebuild parse/decode allocations (the repeated-decode work is replaced
by a memcpy of cached `Vec`s + reused decoded pixels). Exact allocation counts remain un-toolable
safely — Phase 1 D-08 rejected counting `GlobalAlloc` (requires `unsafe impl`); memory is reported via
safe `/proc/self/status` VmHWM sampling only. Stated limitation, not a gap.

## Dependency-addition justification (D-15 / DEP-01-adjacent)

`criterion 0.8.2` is ALREADY in `Cargo.lock` (anatomy/simulation dev-deps, Phase 1 D-10). Adding it to
`app/Cargo.toml` as a dev-dependency with `default-features = false, features = ["cargo_bench_support"]`
adds **NO new lock packages** — the lock diff is exactly one line (`"criterion"` under pulse-atlas,
committed in Task 1). It exists solely to measure the D-13 memoization payoff per D-02/D-05. Benches are
not run in CI. `cargo build --locked` verified lock integrity after the edit.

## Correctness proof (byte-identical behavior)

- `exterior.rs` tests `full_detail_asset` / `cutaway_assets` pass **byte-identical** — exact counts
  preserved (800,000×3 indices; 799,999 / 55,999 triangles; JPEG magic bytes `0xff 0xd8`); unwrap behavior
  unchanged (they call parse/decode/maps directly, unaffected by the caches).
- `cargo test --locked --workspace`: 33 passed / 0 failed / 1 ignored (same as pre-memoization).
- Gates green at commit: fmt 0, clippy `-D warnings --all-targets` 0, test 0.
- Safe-Rust grep: only `app/src/ui/mobile.rs:19` + `app/src/lib.rs:63` (D-16 whitelist, untouched).
- Physiology contract: `MODEL.md` + `simulation/tests/model.rs` + `simulation/examples/performance.rs`
  byte-identical (git diff empty).

## Environment metadata (D-17)

- rustc 1.99.1 (58cf8f9c3 2026-10-13) · cargo 1.99.1 (5f94df478 2026-08-27)
- Kernel 7.3.8-arch1-1 · 12 cores · 32,746,572 kB RAM · RTX 3060 (Vulkan ICD available)
- Global rustflags (`~/.cargo/config.toml`): `-C target-cpu=native -C code-model=small` (recorded, NOT altered)
- HEAD: before 8238aaf (instrument) → after 0d0b51e (memoization); Cargo.lock gained one app-side line.
- **Caveat:** measurement window contaminated by a resident CUDA inference engine (~18 GB RSS, load ~5);
  before/after measured as adjacent in-session pairs (same window), per Wave 1/2 discipline.

## Verdict

PERF-02 ✓ (memoization landed, measured −88.6% rebuild-decode, no test regressions).
MEM-01 ✓ (per-rebuild decode allocations eliminated on cache hit; alloc-count limitation documented).
SAFETY-01 ✓ (zero new unsafe; OnceLock-only). VER-01 ✓ (gates green). D-13 honored (memoization ONLY).
