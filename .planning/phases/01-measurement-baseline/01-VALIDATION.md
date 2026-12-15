---
phase: 1
slug: measurement-baseline
status: complete
nyquist_compliant: true
wave_0_complete: true
created: 2026-12-16
---

# Phase 1 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Canonical task-ID scheme: `<plan>-<task>` (e.g. 01-01-1, 01-02-3), matching the PLAN.md task order.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | cargo test (Rust 1.99.1, edition 2024) + criterion 0.8.2 bench targets |
| **Config file** | Cargo.toml `[[bench]]` targets in simulation/ and anatomy/ (Wave 0 adds criterion dev-dep) |
| **Quick run command** | `cargo test --locked --workspace` (~1 s) + bench smoke `cargo bench -p simulation --locked --bench blood_init --bench cpu_particles -- --sample-size 10` (seconds per target) |
| **Full suite command** | `cargo test --locked --workspace` (~1 s) + `cargo bench --workspace --locked` (FULL statistical run — minutes; PHASE-GATE command, not per-task feedback) |
| **Estimated runtime** | per-task feedback < 60 s (test ~1 s + smoke bench seconds); phase gate minutes |

---

## Sampling Rate

- **After every task commit:** `cargo test --locked --workspace` (~1 s) + smoke bench on the touched crate with `--sample-size 10` (seconds) — stays inside the ~60 s feedback budget
- **After every plan wave:** `cargo fmt --all --check && cargo clippy --locked --workspace --all-targets -- -D warnings && cargo test --locked --workspace` + bench smoke
- **Phase gate (01-02 Task 2):** full `cargo bench --workspace --locked` statistical run (minutes) — recorded once for the baseline; do NOT treat as per-task feedback
- **Before `/gsd-verify-work`:** full suite + full bench run must be green
- **Max feedback latency:** ~60 s per task (full bench run exempt as phase gate)

> Note: Criterion 0.8's CLI flag is `--sample-size`, not `--sample-count` (01-01 deviation). `cargo bench --workspace` also runs each crate's libtest lib-bench target, which rejects Criterion flags — smoke runs therefore use `--bench <name>` filters per crate.

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 01-01-1 | 01-01 | 1 | PERF-01, MEM-02 | T-1-01, T-1-SC | criterion dev-dep compiles; Cargo.lock committed; zero unsafe in benches | bench compile | `cargo bench --workspace --locked --no-run`; `git log -1 --name-only \| grep Cargo.lock` | ✅ (criterion dev-dep + Cargo.lock committed) | ✅ green |
| 01-01-2 | 01-01 | 1 | PERF-01, MEM-02 | T-1-02, T-1-03 | safe VmHWM/statm parsing (Option, no panic); prints `Peak RSS` | bench smoke | `cargo bench -p simulation --locked --bench blood_init --bench cpu_particles -- --sample-size 10` (stdout grep `Peak RSS`) | ✅ (simulation/benches/*) | ✅ green |
| 01-01-3 | 01-01 | 1 | PERF-01, MEM-02 | T-1-03 | atlas_build/mesh_vessels benches green; prints `Peak RSS`; zero unsafe | bench smoke | `cargo bench -p anatomy --locked --bench atlas_build -- --sample-size 10` | ✅ (anatomy/benches/*) | ✅ green |
| 01-02-1 | 01-02 | 2 | VER-01 | T-2-02 | fmt/clippy/test green on execution-time HEAD `ff1059c` | gate commands | `cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets -- -D warnings`; `cargo test --locked --workspace` | ✅ (read-only gate run) | ✅ green |
| 01-02-2 | 01-02 | 2 | PERF-01, MEM-02 | T-2-01, T-2-03 | medians + peak RSS recorded; stdout captured to `target/baseline-capture/` (directory created by the task itself via mkdir -p AFTER cargo clean (post-wipe) — bench runs ordered LAST) | phase-gate bench | smoke: `cargo bench -p simulation/anatomy --locked --bench <name> -- --sample-size 10`; gate: `cargo bench --workspace --locked` (minutes) | ✅ (target/baseline-capture/, task-created post-wipe) | ✅ green |
| 01-02-3 | 01-02 | 2 | PERF-01, MEM-02, VER-01 | T-2-01 | baseline artifact committed with numeric metrics + env metadata | doc check | `grep -c 'Peak RSS' .planning/baselines/phase1-baseline.md`; `git log -1 --name-only` | ✅ (.planning/baselines/phase1-baseline.md + VALIDATION.md) | ✅ green |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

(Real Wave 0 items from 01-RESEARCH.md "Wave 0 Gaps", assigned in 01-01/01-02)

- [x] `simulation/benches/` + `[[bench]]` entries (`blood_init`, `cpu_particles`) + criterion dev-dep in `simulation/Cargo.toml` — Cargo.lock update committed (01-01 Task 1)
- [x] `anatomy/benches/` + `[[bench]]` entry (`atlas_build`) + criterion dev-dep in `anatomy/Cargo.toml` (01-01 Task 1)
- [x] `benches/common.rs` helper modules — VmHWM parse + /proc/self/statm sampling (counting GlobalAlloc REJECTED per D-08: safe-Rust rule binds bench binaries) (01-01 Tasks 2–3)
- [x] `.planning/baselines/` directory + baseline document `phase1-baseline.md` (01-02 Task 3)
- [x] No test-framework install needed — std only

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| *(none)* | — | All phase behaviors have automated verification | — |

*If none: "All phase behaviors have automated verification."*

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or Wave 0 dependencies
- [x] Sampling continuity: no 3 consecutive tasks without automated verify
- [x] Wave 0 covers all MISSING references
- [x] No watch-mode flags
- [x] Feedback latency < 60 s per task (full bench run exempt as phase gate)
- [x] `nyquist_compliant: true` set in frontmatter (01-02 Task 3 fills the map statuses)

**Approval:** approved 2026-12-16