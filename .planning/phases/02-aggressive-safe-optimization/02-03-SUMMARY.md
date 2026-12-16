# 02-03-SUMMARY.md — Memoized GLB parse/mesh/texture decode (Wave 3)

**Plan:** 02-03 (Phase 02-aggressive-safe-optimization) · **Wave:** 3 of 5 · **Date:** 2026-12-16
**Tasks:** 3/3 · **Status:** COMPLETE, all gates green

## Deviation (documented)

The dispatched `gsd-executor` subagent went idle twice mid-Task-1 with ZERO landed work (git clean at
`1db69da`, no bench, no OnceLock). Per the autonomous-mission reliability directive, the **orchestrator
took over execution of this plan manually**, following `02-03-PLAN.md`'s task structure, read_first,
acceptance_criteria, and commit discipline exactly. All mission constraints honored. This is a Rule-1
process deviation (executor unavailable), not a scope/behavior deviation.

One compile-level inline fix during Task 2: the initial `std::array::from_fn` texture loop hit E0507
(cannot move `RgbaImage` out of a borrowed array in an `FnMut` closure). Resolved by extracting an
`upload_texture` helper and passing `&pixels[i]` (borrow, not move) over a slice — no behavior change.

## Tasks & commits

| Task | Commit | What landed |
|---|---|---|
| 1 — instrument | `8238aaf` | app/Cargo.toml criterion dev-dep (cargo_bench_support only) + `[[bench]] asset_decode`; pub uncached `decode_path`; `app/benches/asset_decode.rs`; Cargo.lock +1 line (`"criterion"` under pulse-atlas, NO new packages) |
| 2 — memoization | `0d0b51e` | `std::sync::OnceLock` caches for HEART/CUTAWAY/cutaway-medium/overview parse+decode+maps + JPEG pixel decode per texture set; `load()` rewired to reuse caches (GPU upload per-call, signature unchanged); `renderer.rs` untouched |
| 3 — metrics | `1f5abcf` | `02-METRICS-memoization.md` — measured before/after, honest RSS cost, dependency justification, env metadata |

## Measured before/after (full statistical runs, D-02)

| Metric | BEFORE (uncached) | AFTER (memoized) | Change |
|---|---|---|---|
| asset_decode median | 17.993 ms [17.975, 18.011] | 2.0428 ms [2.0356, 2.0509] | **−88.6% (≈8.8×)** |
| Indices (comparability) | 2,400,000 | 2,400,000 | identical |
| Peak RSS (VmHWM) | 63,660 kB | 99,304 kB | +35,644 kB (cache cost — honest) |

CIs do not overlap — speedup well beyond noise. RSS rise is the real memory-for-speed tradeoff (cache
holds decoded data permanently); reported honestly, not hidden. Net phase memory reduction comes from
Waves 1–2; this group is a PERF-02 runtime win.

## Gate outcomes (all passed)

- `cargo fmt --all --check` — 0
- `cargo clippy --locked --workspace --all-targets -- -D warnings` — 0 (zero warnings)
- `cargo test --locked --workspace` — 33 passed / 0 failed / 1 ignored
- exterior tests `full_detail_asset` / `cutaway_assets` byte-identical (exact counts 800,000×3 /
  799,999 / 55,999 triangles; JPEG magic bytes); unwrap behavior unchanged
- Safe-Rust grep: only `mobile.rs:19` + `lib.rs:63` (D-16 whitelist, untouched) — zero new unsafe
- Physiology contract: `MODEL.md` + `model.rs` + `performance.rs` byte-identical (git diff empty)

## Constraints honored

- D-13 memoization ONLY: no pre-build, no background thread, no startup work.
- `load()` signature + GPU-upload behavior unchanged; `renderer.rs` NOT modified.
- `Mesh` not Clone → cache hits reconstruct Vecs via memcpy (`mesh_clone`); OnceLock over `&'static [u8]`.
- criterion dev-dep adds NO new lock packages (already locked); `--locked` verified.
- LOCAL COMMITS ONLY — never pushed. STATE.md / ROADMAP.md untouched (orchestrator-owned).

## Ready for next wave

Wave 4 (02-04, measure-first parallel CPU-fallback advance) can build on this. The memoized decode path
is independent of the parallel-advance experiment; blood.rs untouched by this plan.
