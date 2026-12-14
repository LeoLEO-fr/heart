# BUGS.md — code review findings

## Resolution in v0.1.5

All four findings have regression coverage. The original review below refers to earlier code and line numbers.

1. **Part names.** Repeated names are intentional for paired structures and branching networks. `Atlas::named` now returns every matching ID. `unique` rejects missing and ambiguous names. `ipsilateral` finds the nearest match on the same side as a reference structure. Carotid and femoral labels now select the patient’s right side explicitly. Each lung opens a capillary bed on its own side. See `names_and_sides_are_explicit`.
2. **Microscopic motion.** The renderer uses `scene.wgsl` for this mode. Accumulators now use double precision. The renderer applies the radial speed profile before wrapping each cell’s distance and angles for the GPU. See `subframe_motion_survives_long_sessions` and `micro_motion_wraps_each_cell_without_jumps`.
3. **Short paths.** Smoothing returns an empty vector for no points and preserves a single point. Vessel construction checks that the input has at least two nodes and reports the vessel name on invalid data. See `smooth_short_paths`.
4. **ECG timing.** The original code preserved stored samples. Repeated subtraction in single precision could defer a sample at an exact boundary, including the 25th sample in a 100 ms tick. History now advances from the phase at the start of each tick and carries only the fractional sample count. See `ecg_rate_edit_between_samples`.

## Original review

Manual review of all 22 `.rs`/`.wgsl` sources (anatomy, simulation, app, shaders),
plus `cargo test --locked -p simulation --test model` (passes: 3209 parts,
546 933 segments, 9244 seed cells; default params → 5.04 L/min, 120/80 mmHg).

No crash-level or correctness bugs found. Items below are latent or cosmetic.

## 1. Duplicate part names (minor, latent)

`anatomy/src/network.rs` creates several parts more than once under the same name:

- `"Descending aorta"` — lines 228 and 281 (two separate `path()` calls).
- `"Azygos vein"` — line 240, then again via `pair()` at line 272 (loop `k in 0..3`),
  plus `"Thoracic aorta"` ×3 from the same loop.
- `"Lobar artery"/"Lobar vein"` (line 356) repeat per lung via the same `pair()` site.

`Atlas::named()` (`anatomy/src/lib.rs:189-191`) returns the **first** match and
`.unwrap()`s, so a lookup of a duplicated name silently resolves to the first
instance (and panics with an unhelpful message if a name is ever misspelled).

No functional impact today: all current lookups (`ui/mod.rs:139-142`,
`ui/viewport.rs:362-374`) target uniquely-named parts. Risk is future lookups
of "Descending aorta"/"Azygos vein" hitting the wrong instance.

## 2. Unbounded f32 accumulators `travel` / `steady` (low, cosmetic)

`simulation/src/lib.rs:84-86`: `self.travel` and `self.steady` grow without bound.
They are consumed as `fract(offset + travel / 30.)` in `flow.wgsl`/`blood.rs`.
After roughly 150+ simulated hours at 1× speed (or far less at high `speed`),
f32 mantissa loss degrades particle-offset smoothness. Restarting the sim resets
them. Purely visual; no overflow/NaN path.

## 3. `smooth()` panics on empty input (latent)

`anatomy/src/lib.rs:196`: `nodes.len() - 1` underflows (and line 207
`nodes.last().unwrap()` panics) if called with an empty slice. No current caller
passes an empty `&[]` (all `path()` call sites provide ≥2 points), so this is
dead-code-safe today but fragile for new anatomy.

## 4. ECG history artifact after HR change (very minor, cosmetic)

`simulation/src/ecg.rs` `History::advance` drains its backlog using the **current**
`hr` to reconstruct phase. Immediately after an HR edit, up to ~0.1 s of history
is re-labelled with the new rate, producing a brief sub-0.1 s distortion in the
trace. Self-corrects within one window of samples; note the code comment at
`ui/panels.rs:419-420` shows label placement deliberately avoids this, but the
sample values themselves carry the artifact.

## Checked and dismissed

- `renderer.rs:304` hard-coded `132` micro-mode instances — buffer holds 9244
  cells; in range. Magic number only.
- `ui/mod.rs:100,191` `guide = blood.seeds[0]` — seeds verified non-empty (9244).
- `panels.rs:438` `points.last().unwrap()` — `History::new` pre-fills `HISTORY`
  samples, so `points` is never empty.
- Division by `p.diameter` in `Params::velocity/pressure` and the linked
  "Velocity via diameter" slider (`panels.rs:144-194`) — slider ranges
  (hr 40–180, sv 35–125, diameter 0.65–1.45, speed 0.1–2.0) prevent div-by-zero.
- `Cell::advance` (blood.rs) vs `flow.wgsl` `advance` — field-by-field identical
  (gate handling, rate formula, wrap); no infinite-loop path since all segment
  speeds > 0 and zero-rate segments `break`.
- `frame.wgsl` prelude vs `scene.wgsl`/`flow.wgsl` — no duplicated declarations.
