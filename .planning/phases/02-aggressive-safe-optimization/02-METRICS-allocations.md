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
