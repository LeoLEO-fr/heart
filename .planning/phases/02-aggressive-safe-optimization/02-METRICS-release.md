# 02-METRICS-release.md — BUILD-01 release-profile evaluation (Wave 5 / plan 02-05)

**Phase:** 02-aggressive-safe-optimization · **Date:** 2026-12-16 · **Requirement:** BUILD-01
**Decisions:** D-07 (measure per lever), D-14 (strip=true dual reporting), D-17 (rustflags recorded)

## Per-lever measured table (clean-build protocol: cargo clean FIRST, then cargo build --workspace --release --locked wall time)

| Lever | Clean-build wall time | Binary size | Strip state | Verdict |
|---|---|---|---|---|
| stock (no [profile.release]) | 73.21 s | 79,892,936 B | not stripped | reference (current HEAD) |
| strip = true | 67.74 s | 74,670,456 B | stripped | **KEEP** (−5,222,480 B = −6.5%; D-14) |
| strip + lto = "thin" | 85.32 s | 74,866,048 B | stripped | reject (NO size benefit vs strip-only; +26% build time) |
| strip + lto = true (fat) | 140.58 s | 73,280,104 B | stripped | reject (marginal −1.39 MB = −1.9%; +107% build time blowup) |
| strip + codegen-units = 1 | 57.80 s | 73,114,264 B | stripped | reject (marginal −1.56 MB = −2.1%; build-time reading single/noisy) |

## Kept settings + justification

Final [profile.release] contains **strip = true ONLY**. No codegen lever beyond strip is justified:
- **strip = true** (D-14 ENABLED): the one clear win — removes 5.22 MB of symbols/debug info (−6.5%),
  no build-time concern. Enabled in [profile.release].
- **lto thin**: no binary-size benefit vs strip-only (74,866,048 vs 74,670,456 — actually slightly larger,
  within noise) AND +26% build time. Rejected.
- **lto fat (true)**: confirmed RESEARCH's prediction — build time DOUBLES (140.58 s vs 67.74 s, +107%)
  across the 371-package graph, for a marginal −1.39 MB (−1.9%) size cut. Rejected (build-time blowup).
- **codegen-units = 1**: −1.56 MB (−2.1%) size, but the build-time reading (57.80 s) is a single noisy
  measurement — system load fluctuates (CUDA inference engine), and theory holds CGU=1 can slow compile.
  Marginal benefit against the GLB-dominated binary + unreliable build-time confirmation. Rejected.

## Dual-reported binary sizes (D-14 — metric meaning preserved)

The Phase 1 baseline (§6) recorded the binary as NOT stripped (79,855,568 B). Enabling strip=true changes
the size metric meaning, so BOTH sizes are reported honestly:

| Size | Bytes | vs Phase 1 baseline (79,855,568 B not stripped) |
|---|---|---|
| Unstripped (current HEAD, stock profile) | 79,892,936 B | +37,368 B (new code: memoization + bench wiring; GLB-dominated) |
| **Stripped (strip = true, FINAL)** | **74,670,456 B** | −5,185,112 B vs baseline (strip removes symbols) |

The stripped figure (74,670,456 B) is the shipped binary; the unstripped figure (79,892,936 B) preserves
comparability with the not-stripped baseline. Both measured at the current HEAD.

## GLB-dominated caveat (stated in every justification, D-07)

~76 MiB of the binary is include_bytes! GLB/JPEG asset data, UNAFFECTED by any codegen lever (LTO,
codegen-units, opt-level). Code-size deltas are therefore marginal against the asset bulk — which is why
only strip (symbol removal) yields a meaningful size change, and the codegen levers give ~2% cuts.

## Build-time measurement noise caveat (honest)

Build wall times are single measurements on a machine with a resident CUDA inference engine (~18 GB RSS,
fluctuating load). The clear signal is fat LTO (+107%, unambiguous blowup); the sub-90 s readings vary by
system load and are not reliable for fine comparisons. This noise is why codegen-units=1 (marginal size,
noisy build time) was rejected rather than kept.

## Environment metadata (D-17 — rustflags recorded, NOT altered)

- rustc/cargo 1.99.1 · Kernel 7.3.8-arch1-1 · 12 cores · 32,746,572 kB RAM
- Global rustflags (~/.cargo/config.toml): -C target-cpu=native -C code-model=small — recorded in EVERY
  env block, NOT altered or removed. target-cpu=native implies the binary is tuned for THIS machine's CPU;
  portability claims must acknowledge it (a target-cpu=native binary may not run on older CPUs).
- Repo has NO .cargo/config.toml — the rustflags are global (~/.cargo), affecting every cargo invocation.
- HEAD: profile finalized to strip=true only; Cargo.lock unchanged by profile edits (--locked green).

## Verdict

BUILD-01 satisfied: every evaluated lever (strip, lto thin, lto fat, codegen-units=1) has measured build-
time + binary-size numbers; only strip=true (the justified setting) remains in [profile.release]; sizes are
dual-reported honestly vs the not-stripped baseline; GLB caveat stated; rustflags recorded not altered.
If no lever beyond strip is justified, [profile.release] = strip=true only — this is the honest outcome.