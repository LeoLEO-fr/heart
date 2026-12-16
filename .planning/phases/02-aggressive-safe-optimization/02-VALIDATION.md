---
phase: 2
slug: aggressive-safe-optimization
status: draft
nyquist_compliant: false
wave_0_complete: true
created: 2026-12-16
---

# Phase 2 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | cargo test (Rust 1.99.1, edition 2024) + criterion 0.8.2 bench targets + capture parity tests |
| **Config file** | existing Cargo.toml [[bench]] targets (simulation/anatomy) + app capture tests (#[ignore]) |
| **Quick run command** | `cargo test --locked --workspace` |
| **Full suite command** | `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace` |
| **Estimated runtime** | ~2 seconds (unit) + minutes (full Criterion benches) |

---

## Sampling Rate

- **After every task commit:** Run `cargo test --locked --workspace` (+ `--sample-size 10` smoke bench after physics-adjacent tasks; smoke medians are feedback only, never the authoritative number — D-02/T-2-03)
- **After every plan wave:** Run `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace` (+ full statistical bench runs as PHASE-GATE)
- **Before `/gsd-verify-work`:** Full suite must be green
- **Max feedback latency:** ~2 seconds (unit gates); benches are phase-gate, not per-task

---

## Per-Task Verification Map

Canonical task IDs: 02-01-1..3, 02-02-1..3, 02-03-1..3, 02-04-1..2 (NO 02-04-3), 02-05-1..3 — 14 rows.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 02-01-1 | 01 | 1 | MEM-01, MEM-02 | T-2-02 | Exact build-loop filter pre-pass (`>= 0.00001` keep) so geometry reserve cannot under-size; Peak RSS watched vs 19,848 kB; storage_bytes() unchanged ("Segment bytes: 7206420") | bench + unit | `cargo bench --workspace --locked --bench blood_init` + `cargo test --locked --workspace` | ✅ committed 760db23 | ✅ green |
| 02-01-2 | 01 | 1 | MEM-01, MEM-02 | T-2-02 | Capacity-only reserves (smooth pre-pass, network_mesh single-upfront reserve_exact, surface grid reserve); vessels vertex cap exact 591,256 (over=0) vs geometric 1,048,576; no literal/threshold/value altered | bench + unit | `cargo bench --workspace --locked --bench atlas_build` + `cargo test --locked --workspace` | ✅ committed c30bc72 | ✅ green |
| 02-01-3 | 01 | 1 | VER-01, SAFETY-01 | T-2-01 | Constant-sync test pins every shared literal (64 workgroup, 0.26/0.055/0.19 clamp, 137 stride, 0.68 fill, 0.618034 golden, 38/26 speeds) between blood.rs and flow.wgsl via read-only include_str!; Cell::advance edge cases pin current semantics; no FFI/unsafe | unit | `cargo test --locked -p simulation --test tracer` | ✅ created by 02-01-3 (tracer.rs + validation map) | ✅ green |
| 02-02-1 | 02 | 2 | MEM-01, MEM-02 | T-2-05, T-2-08 | ONE atomic commit changes blood.rs Segments/Cell encoding + flow.wgsl binding 3 + renderer.rs together (D-11); tracer constant-sync proves unchanged literals; WGSL is pure shader text, no host-side unsafe | unit + capture | `cargo test --locked --workspace` + `cargo test --locked capture -- --ignored` | ✅ source files exist; change pending | ⬜ pending |
| 02-02-2 | 02 | 2 | VER-01 | T-2-06 | Capture parity (0.001) + PULSE_CPU=1 variant gate before any layout claim lands; any failure → git revert + documented negative result; model + tracer tests re-run in same gate set | capture + unit | `cargo test --locked capture -- --ignored` + `cargo test --locked -p simulation` | ✅ capture tests exist | ⬜ pending |
| 02-02-3 | 02 | 2 | MEM-01, MEM-02 | T-2-07 | Only measured memory reduction (Segment bytes 7,206,420 → ~4,185,784) + parity transcribed; no invented GPU latency (CPU-only harness); throughput arithmetic shown | bench + doc | `cargo bench --workspace --locked --bench blood_init` | ❌ → 02-METRICS-routes.md created by 02-02-3 | ⬜ pending |
| 02-03-1 | 03 | 3 | PERF-02 | T-2-12, T-2-SC | criterion 0.8.2 already in Cargo.lock (no new package); cargo_bench_support-only features (Phase 1 D-10 precedent); `cargo build --locked` verifies lock integrity | build + bench | `cargo build --locked` + `cargo bench -p pulse-atlas --bench asset_decode` | ❌ → app/benches/asset_decode.rs + Cargo.toml dev-dep created by 02-03-1 | ⬜ pending |
| 02-03-2 | 03 | 3 | MEM-01, PERF-02 | T-2-09, T-2-13 | std::sync::OnceLock over &'static [u8] — safe by construction (D-04); existing full_detail_asset/cutaway tests assert EXACT counts (800,000x3 indices, 799,999/55,999 triangles, JPEG magic) and stay byte-identical | unit + bench | `cargo test --locked -p pulse-atlas` + asset_decode bench | ✅ exterior.rs + asset tests exist; memoization pending | ⬜ pending |
| 02-03-3 | 03 | 3 | PERF-02, MEM-01 | T-2-11 | BEFORE measured BEFORE cache code lands (Task 1 order); same entry point + printed constant in both runs; full statistical runs only (smoke excluded per D-02) | bench + doc | `cargo bench -p pulse-atlas --bench asset_decode` | ❌ → 02-METRICS-memoization.md created by 02-03-3 | ⬜ pending |
| 02-04-1 | 04 | 4 | PERF-02 | T-2-15, T-2-16 | D-12 measure-first: single-thread baseline measured before parallel code; deterministic numeric rule stated in doc; workload constants unchanged (D-02) | bench | `cargo bench -p simulation --bench parallel_advance` | ❌ → simulation/benches/parallel_advance.rs created by 02-04-1 | ⬜ pending |
| 02-04-2 | 04 | 4 | PERF-02, SAFETY-01 | T-2-14, T-2-15 | Helper calls the SAME Cell::advance per cell (single source of truth); cells independent + immutable segments; adopt ONLY on measured median ≥ 5% with non-overlapping CIs; std-only threads (rayon NOT adopted, D-15); capture parity + PULSE_CPU=1 gate before adoption | bench + capture | `cargo bench -p simulation --bench parallel_advance` + `cargo test --locked capture -- --ignored` (PULSE_CPU=1) | ✅ blood.rs/renderer.rs exist; parallel code pending | ⬜ pending |
| 02-05-1 | 05 | 5 | DEP-01 | T-2-18 | Grep use sites RE-VERIFIED at execution HEAD (research refs may have drifted post waves 1-4); evidence table with file:line refs committed | doc (grep evidence) | `grep -rn` audit committed to 02-DEP-AUDIT.md | ❌ → 02-DEP-AUDIT.md created by 02-05-1 | ⬜ pending |
| 02-05-2 | 05 | 5 | BUILD-01 | T-2-19, T-2-20, T-2-21 | D-07: every lever measured (clean-build wall time vs 60.55 s, size vs 79,855,568 B) before keeping; D-14 dual reporting (stripped AND unstripped); D-17 rustflags recorded, config NOT altered | build + bench | `cargo build --locked --release` + size measurement | ❌ → 02-METRICS-release.md created by 02-05-2 | ⬜ pending |
| 02-05-3 | 05 | 5 | VER-01 | T-2-22 | Medians transcribed verbatim from full statistical runs; physiology diff check (empty since ff1059c) + safety grep output pasted as evidence | full suite | `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace` | ❌ → 02-METRICS-phase-gate.md created by 02-05-3 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

Existing cargo/criterion/capture infrastructure covers all phase requirements. There is NO Wave 0 task in this phase. `simulation/tests/tracer.rs` is an additive Wave-0-adjacent test created by task 02-01-3 (Wave 1) — it closes the last CPU/GPU drift-enforcement gap (D-01(d)) and, once it exists and passes, `wave_0_complete: true` reflects INFRASTRUCTURE coverage (existing cargo/criterion/capture + the tracer test), not a Wave 0 task.

- [x] Existing cargo test + criterion bench + capture parity infrastructure covers all requirements
- [x] `simulation/tests/tracer.rs` created by 02-01-3 (constant-sync + Cell::advance edge cases) — passes (5 tests)

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Visual/render correctness of optimized meshes | MEM-01 | Geometry is procedural; parity is checked numerically, but visual sanity is human-reviewed | Run capture tests, inspect `target/*.png` against Phase 1 references |

*All other phase behaviors have automated verification (cargo test/bench gates).*

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies (14 rows mapped)
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references (tracer.rs closes the drift gap)
- [ ] No watch-mode flags
- [x] Feedback latency < 2s (unit gates)
- [ ] `nyquist_compliant: true` set in frontmatter — **verifier owns this sign-off; left false**

**Approval:** {pending — /gsd-verify-work owns Nyquist sign-off}
