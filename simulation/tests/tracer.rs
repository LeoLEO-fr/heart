//! CPU/GPU drift enforcement (D-01(d)) — safe Rust, no Vulkan, no FFI, no raw pointers.
//! Additive only: simulation/tests/model.rs stays byte-identical (D-03).
//!
//! Group 1 pins the hand-maintained copies of physics constants between the Rust
//! `Cell::advance` / `Blood::new` and the WGSL `advance` kernel (T-2-01). The
//! shader text is read via cross-crate `include_str!` — an acceptable read-only
//! test dependency (PATTERNS), never compiled or FFI'd.
//! Group 2 unit-tests `Cell::advance` edge cases on synthetic Segments, asserting
//! the CURRENT implementation's behaviour (documents semantics; forces no change).

use simulation::blood::{Cell, Route, Run, Segment, Segments};

// Read-only cross-crate includes of the duplicated-advance sources.
const FLOW_WGSL: &str = include_str!("../../app/src/flow.wgsl");
const BLOOD_RS: &str = include_str!("../src/blood.rs");
const RENDERER_RS: &str = include_str!("../../app/src/renderer.rs");

#[test]
fn wgsl_matches_rust_constants() {
    // Workgroup size 64 (flow.wgsl:8) ≡ renderer.rs dispatch div_ceil(64).
    assert!(FLOW_WGSL.contains("@workgroup_size(64)"));
    assert!(RENDERER_RS.contains("div_ceil(64)"));
    // Radius clamp: blood.rs `(s.start[3] * 0.26).clamp(0.055, 0.19)` ≡
    // flow.wgsl `clamp(s.start.w*0.26,0.055,0.19)` (flow.wgsl:29). Same values.
    assert!(FLOW_WGSL.contains("clamp(s.start.w*0.26,0.055,0.19)"));
    assert!(BLOOD_RS.contains("0.26).clamp(0.055, 0.19)"));
    // Rust-side construction constants (blood.rs only — not in the shader). Pinned
    // so any edit is caught: stride 137 (:61), fill 0.68 (:130), golden-ratio
    // 0.618034 (:134), transit speeds 38/26 (:80-81).
    assert!(BLOOD_RS.contains("137"));
    assert!(BLOOD_RS.contains("0.68"));
    assert!(BLOOD_RS.contains("0.618034"));
    assert!(BLOOD_RS.contains("38."));
    assert!(BLOOD_RS.contains("26."));
}

/// A single geometry segment helper: start xyz + radius, delta xyz + travel time,
/// gate[0] valve group (1=eject, 2=fill, 0=free), gate[1] pulsatility.
fn seg(start: [f32; 4], delta: [f32; 4], gate: [f32; 4]) -> Segment {
    Segment {
        start,
        delta,
        data: [0.; 4],
        gate,
    }
}

/// Build a single-run, single-route Segments wrapping the given geometry.
/// Re-derived for the run-table: one contiguous run [0, len) and one route
/// owning it; cell state is run-local [offset, progress, run, route_id].
fn single_route(geometry: Vec<Segment>) -> Segments {
    let len = geometry.len() as u32;
    Segments {
        geometry,
        runs: vec![Run { base: 0, len }],
        routes: vec![Route {
            first_run: 0,
            run_count: 1,
        }],
    }
}

fn cell(o: f32, t: f32, run: f32, route_id: f32) -> Cell {
    Cell {
        pos: [0.; 4],
        data: [0.; 4],
        state: [o, t, run, route_id],
    }
}

#[test]
fn advance_gate_rate_zero_breaks() {
    // gate[0]==1 selects eject; eject==0 => rate<=0 => the loop breaks at once.
    let segments = single_route(vec![seg(
        [0., 0., 0., 1.],
        [1., 0., 0., 1.],
        [1., 0., 0., 0.],
    )]);
    let mut c = cell(0., 0., 0., 0.);
    // flow = [dt, pulse, eject, fill]; eject=0 kills the gate-1 rate.
    c.advance(&segments, [1.0, 1.0, 0.0, 1.0]);
    assert_eq!(c.state[0], 0.); // offset unchanged — no advancement
    assert_eq!(c.state[1], 0.); // t unchanged
    // Position stays at the segment start (t==0), radius clamped to 0.19.
    assert!((c.pos[0] - 0.).abs() < 1e-6);
    assert!((c.pos[3] - 0.19).abs() < 1e-6);
}

#[test]
fn advance_wraps_at_route_end_to_first() {
    // Closed 2-segment route (one run); a cell on the LAST segment with enough dt
    // crosses it, offset reaches the run len, wraps back to the route's first run,
    // then partially crosses the first segment.
    let segments = single_route(vec![
        seg([0., 0., 0., 1.], [1., 0., 0., 1.], [0., 0., 0., 0.]),
        seg([1., 0., 0., 1.], [1., 0., 0., 1.], [0., 0., 0., 0.]),
    ]);
    let mut c = cell(1., 0., 0., 0.);
    // dt=1.5, rate=1 (gate 0), each duration=1: cross seg1 fully (dt->0.5,
    // offset 2>=run len 2 -> wrap to run 0 offset 0), then 0.5 into seg0 => t=0.5.
    c.advance(&segments, [1.5, 1.0, 1.0, 1.0]);
    assert_eq!(c.state[0], 0.); // wrapped offset>=run len -> first run, offset 0
    assert!((c.state[1] - 0.5).abs() < 1e-6); // partial progress into first segment
    // Position on seg0 at t=0.5: x = 0 + 1*0.5.
    assert!((c.pos[0] - 0.5).abs() < 1e-6);
}

#[test]
fn advance_consumes_short_segments_without_cutting_bends() {
    // 5 short segments (travel time 0.1 each, rate=1 => duration 0.1). dt=0.35 must
    // cross three full segments (offset 0->1->2->3, t reset to 0 at every boundary —
    // the loop follows the centreline, never cutting a bend) then sit 0.5 into the 4th.
    let geometry: Vec<Segment> = (0..5)
        .map(|i| seg([i as f32, 0., 0., 1.], [1., 0., 0., 0.1], [0., 0., 0., 0.]))
        .collect();
    let segments = single_route(geometry);
    let mut c = cell(0., 0., 0., 0.);
    c.advance(&segments, [0.35, 1.0, 1.0, 1.0]);
    assert_eq!(c.state[0], 3.); // crossed 3 full short segments, now in the 4th
    assert!((c.state[1] - 0.5).abs() < 1e-6); // 0.05 remaining / 0.1 duration
    // Position on seg3 at t=0.5: x = 3 + 1*0.5.
    assert!((c.pos[0] - 3.5).abs() < 1e-6);
}

#[test]
fn advance_closed_route_returns_to_first_cell_state() {
    // Closed 2-segment route (one run); a cell at the FIRST segment with dt that
    // crosses the whole route wraps back to the first run with t==0 — identical to
    // its initial run-local state.
    let segments = single_route(vec![
        seg([0., 0., 0., 1.], [1., 0., 0., 1.], [0., 0., 0., 0.]),
        seg([1., 0., 0., 1.], [1., 0., 0., 1.], [0., 0., 0., 0.]),
    ]);
    let mut c = cell(0., 0., 0., 0.);
    // dt=2.0 crosses seg0 (dt->1, offset 1) then seg1 (dt->0, offset 2>=run len 2
    // -> wrap to run 0 offset 0).
    c.advance(&segments, [2.0, 1.0, 1.0, 1.0]);
    assert_eq!(c.state, [0., 0., 0., 0.]); // returned exactly to the first-cell state
    assert!((c.pos[0] - 0.).abs() < 1e-6);
}
