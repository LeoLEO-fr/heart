# Phase 2 — Allocation-Reduction Metrics (group 1, plan 02-01)

Written justification + measured before/after per D-05. **Only full-statistical Criterion medians enter before/after claims** (T-2-03 mitigation); smoke medians are excluded — they are not comparable (Phase 1: 6.68 smoke vs 5.75 full). Every figure below is transcribed verbatim from bench stdout of that run; nothing invented.

## Environment metadata (D-02/D-17)

| Item | Value |
|------|-------|
| Global rustflags (~/.cargo/config.toml, user-global, recorded NOT altered per D-17) | `-C target-cpu=native -C code-model=small` |
| Bench profile | release (stock — no [profile.release] override) |
| Criterion config | 0.8.2 defaults: 100 samples, 3 s warm-up, 5 s measurement target |
| Workload constants | unchanged: Blood::new on Atlas::build() fixture (PARTICLE_FRAMES=600 / TICK_DT=1/60 untouched — not used by these targets) |
| Cargo | `--locked` on every command; runs sequential and isolated; no capture tests during bench runs (D-08) |
| Before HEAD | ff1059c (Phase 1 baseline, code unchanged since — only .planning docs commits) |
| After HEAD | a26f63d + task-1 change |

## blood_init/Blood::new — Task 02-01-1 (reserve-driven geometry)

Change: ONE pre-pass in `Blood::new` counts the segments the build loop will push using the IDENTICAL filter (`length >= 0.00001` kept) and the identical first-occurrence rule (`ranges[id] == None` mirrored by `built[id]`), then `segments.geometry.reserve(est)`. Capacity-only: no literal, threshold, or computed value changed. Routes deliberately NOT reserved (wholesale-replaced by plan 02-02 route table, D-11).

| Metric | Before (Phase 1 baseline) | After (measured) | Delta |
|--------|--------------------------|------------------|-------|
| Median latency | **5.7454 ms** [5.7247, 5.7673] | **5.4001 ms** [5.3533, 5.4473] | −0.3453 ms (−6.0%) |
| Peak RSS (VmHWM) | **19,848 kB** | **18,024 kB** | −1,824 kB (−9.2%) |
| Resident sampler max | 18,156 KiB | 17,096 KiB | −1,060 KiB |
| Segment bytes (storage_bytes) | **7,206,420** | **7,206,420** (unchanged — printed constant intact) | 0 |

Justification: the 65,245-entry geometry vector (4,175,680 B) was previously grown by geometric realloc (multiple full-buffer copies during growth). An exact pre-pass reserve removes that growth. Latency drops ~6%; peak RSS DROPS (MEM-02 win, no over-reserve risk — estimate is exact by construction, mirroring the build loop's own filter). Criterion's own stored-baseline comparison printed −9.53% (p < 0.05) against the prior smoke record; the authoritative absolute medians are above.

Gates at commit time: fmt 0 · clippy `-D warnings --all-targets --locked --workspace` 0 · test 28 passed / 0 failed / 1 ignored · MODEL.md + simulation/tests/model.rs byte-identical (`git diff HEAD` empty) · unsafe grep: only app/src/ui/mobile.rs:19 and app/src/lib.rs:63 (D-16 whitelist, untouched).


## ⚠ Environment contamination discovered during Task 2 (honest-reporting note, T-2-03)

While measuring Task 2, a resident CUDA LLM inference engine (the `strata --serve` process powering this session) was found on the machine: ~18 GB RSS, load average ~5 on 12 cores, running since 01:24. Re-measuring the BASELINE code (git-identical to Phase 1 HEAD ff1059c — `git diff` empty for all code) in this environment gave:

| Bench | Baseline code, current env | Documented Phase 1 baseline |
|-------|---------------------------|------------------------------|
| blood_init | 6.7619 ms | 5.7454 ms |
| atlas_build | 2.69–2.72 ms | 2.7096 ms (reproducible) |
| mesh_vessels | 42.9–47.7 ms | 27.891 ms |

So **mesh_vessels and blood_init are NOT cleanly comparable to the documented baseline in this loaded environment** (memory-bound workloads are sensitive to the resident engine). atlas_build IS reproducible. To stay honest, the Task 2 before/after below are measured as an **adjacent in-session pair** (baseline code, then changed code, minutes apart, same load window) rather than against the documented baseline alone. The documented baseline figures are still recorded for reference.

## atlas_build — Task 02-01-2 (smooth() reserve, anatomy graph path)

Change: `smooth()` replaces `vec![]` + push with a pre-pass summing the exact per-segment counts (`clamp(dist*2.5, 5, 30)`, same expression as the build loop) → `Vec::with_capacity(total + 1)`. Fresh vec per call, exact capacity, no push growth. `smooth_short_paths` test unmodified (additive-only, D-05).

| Metric | Documented baseline | Adjacent before (baseline code) | After (measured) | Delta |
|--------|--------------------|--------------------------------|------------------|-------|
| Median latency | 2.7096 ms [2.7032, 2.7171] | 2.7182 ms [2.7159, 2.7205] | **2.3661 ms** [2.3643, 2.3686] | −12.9% (adjacent) / −12.7% (vs documented) |

Justification: eliminating per-path push growth in the resampling hot loop (network.rs:17 ← `Atlas::build` → `network()`). Clear, reproducible latency win.

## mesh_vessels — Task 02-01-2 (network_mesh single-upfront reserve)

Change: `network_mesh` pre-computes the exact total vertex/index capacity for every vessel tube using the SAME ring/step selection as `tube()`, then a single `reserve_exact` before the tube loop. `tube()` itself carries no per-tube reserve (see deviation below).

| Metric | Documented baseline | Adjacent before (baseline code) | After (measured) | Delta |
|--------|--------------------|--------------------------------|------------------|-------|
| Median latency | 27.891 ms [27.846, 27.942] | 47.744 ms [47.690, 47.801] | 47.777 ms [47.688, 47.875] | neutral (+0.07%, within noise) |
| Peak RSS (VmHWM, anatomy process) | 74,908 kB | 71,116 kB | 71,940 kB | +824 kB (adjacent, noise) / −3.7% (vs documented) |

**Capacity audit (the measured MEM-01 win — `Mesh::vessels(&atlas, true)`):**

| | Baseline (geometric growth) | After (single-upfront reserve_exact) |
|---|----------------------------|--------------------------------------|
| vertices len / cap | 591,256 / 1,048,576 (over 457,320) | 591,256 / **591,256 (over 0 — exact)** |
| indices len / cap | 3,567,828 / 6,291,456 | 3,567,828 / 6,689,160 (sew bridge grows once) |

Vertex capacity drops from 1,048,576 to the exact 591,256 (**−457,320 vertices ≈ −29 MB of capacity**), and vertex reallocs go from ~10 (amortized growth) to **0**. mesh_vessels is compute-bound (per-vertex trig/normalize + bridge hull), so removing the vertex reallocs does not move the 47 ms latency in this environment — the honest result is an **allocation reduction (MEM-01), not a latency win**. The indices bridge (`sew`) appends ~223k indices after the tubes and grows the index vec once (cap 6,689,160 vs baseline 6,291,456); this is inherent (bridge count is not pre-computable) and minor.

## surface() — Task 02-01-2 (startup meshes, not benched)

Change: `surface()` reserves the exact grid capacity upfront — `(nx+1)*(ny+1)` vertices, `nx*ny*6` indices (mirrors the `i * j > 0` build condition) via `reserve_exact`. `Mesh::heart(&atlas, false)` audit: vertices len/cap **25,952 / 25,952 (exact** vs baseline geometric 32,768**)**; indices **148,032 / 148,032 (exact** vs baseline 196,608**)**. Allocation reduction for heart/cell/reference/micro startup meshes.

## Deviation — tube() reserve relocated to network_mesh (Rule 1/2, measured)

The plan's literal Task-2 wording reserves inside `tube()` before its push loops. Measured, that is **pathological on the accumulating mesh vec**:
- `reserve_exact` per tube → one realloc per tube call, each copying the growing vec → **O(n²) copying**. Measured: mesh_vessels **494–515 ms (≈10× slower)** and Peak RSS **115 MB** (each realloc's new+old buffers coexist).
- amortized `reserve` per tube → rare reallocs but compounds to **~2× capacity** (cap 1,171,456 vs baseline 1,048,576) → RSS regression (86 MB), no latency gain.

A standalone realloc-count experiment (300 simulated tubes) confirmed: per-tube `reserve_exact` = 300 reallocs; single upfront reserve = **0 reallocs**; no reserve = 10 reallocs. Therefore the reserve-driven construction is landed as a **single-upfront exact total reserve in `network_mesh`** (the function that drives the tube pushes collectively), giving exact capacity + zero vertex reallocs. `anatomy/src/mesh.rs` still contains `reserve` (network_mesh + surface); `tube()` builds with pre-computed capacity supplied by network_mesh. This satisfies the must-have intent ("build vertex/index vectors with pre-computed capacity instead of push-growth") and is justified by the measured numbers above (D-05 anti-blind-rewrite, T-2-02 over-reserve guard).

Gates at Task 2 commit: fmt 0 · clippy `-D warnings --all-targets --locked --workspace` 0 · test 28 passed / 0 failed / 1 ignored · MODEL.md + simulation/tests/model.rs byte-identical · unsafe grep only mobile.rs:19 + lib.rs:63.