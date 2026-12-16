use anatomy::{Atlas, Kind};
use simulation::*;
#[test]
fn units_and_calibration() {
    let mut p = Params::default();
    assert_eq!(p.output(), 5.04);
    assert!((p.velocity() - 19.2).abs() < 0.1);
    let (s, d) = p.pressure();
    assert!((s - 120.).abs() < 0.001 && (d - 80.).abs() < 0.001);
    let speed = p.velocity();
    p.diameter = 0.8;
    assert!((p.velocity() - speed / 0.64).abs() < 0.001);
    assert!(p.pressure().1 > d);
    p.hr = 100.;
    p.sv = 80.;
    assert_eq!(p.output(), 8.);
}
#[test]
fn valves_are_exclusive_and_synchronized() {
    for k in 0..1000 {
        let b = Beat {
            phase: k as f32 / 1000.,
        };
        let [_, _, out, inlet] = b.motion(70.);
        assert_eq!(out * inlet, 0.);
    }
    let b = Beat { phase: 0.45 };
    assert_eq!(b.motion(70.)[2], 1.);
    assert!(b.motion(90.)[1] > b.motion(60.)[1]);
    assert!(ecg(0.083) > 0.1 && ecg(0.234) > 0.99 && ecg(0.26) < 0. && ecg(0.512) > 0.22);
}
#[test]
fn clock_and_pause() {
    let mut sim = Sim::default();
    sim.params.hr = 90.;
    sim.params.speed = 0.5;
    for _ in 0..100 {
        sim.tick(0.01);
    }
    assert!((sim.beat.phase - 0.75).abs() < 0.001);
    let history = sim.history.samples.clone();
    let phase = sim.beat.phase;
    sim.paused = true;
    assert_eq!(sim.tick(0.1)[0], 0.);
    assert_eq!(sim.history.samples, history);
    assert_eq!(sim.beat.phase, phase);
    sim.paused = false;
    for _ in 0..1600 {
        sim.tick(0.01);
    }
    assert_eq!(sim.history.samples.len(), HISTORY);
    assert_eq!(
        sim.history
            .samples
            .iter()
            .zip(sim.history.samples.iter().skip(1))
            .filter(|(x, y)| **x < 0.65 && **y >= 0.65)
            .count(),
        12
    );
}
#[test]
fn tracers_traverse_both_loops() {
    let a = Atlas::build();
    let b = blood::Blood::new(&a);
    println!(
        "{} parts, {} systemic and {} pulmonary paths, {} segments, {} particles",
        a.parts.len(),
        a.systemic.len(),
        a.pulmonary.len(),
        b.segments.routes.len(),
        b.seeds.len()
    );
    let mut sim = Sim::default();
    let mut c = b.seeds[0];
    let mut ids = Vec::new();
    let mut oxygen = Vec::new();
    for _ in 0..9000 {
        c.advance(&b.segments, sim.tick(0.01));
        let p = &a.parts[c.data[2] as usize];
        if ids.last() != Some(&c.data[2]) {
            ids.push(c.data[2]);
            if p.kind == Kind::Bed {
                oxygen.push(c.data[0])
            }
        }
        assert!((0.0..=1.).contains(&c.data[0]));
        if ids.len() > 1 && ids[0] == *ids.last().unwrap() {
            break;
        }
    }
    assert_eq!(ids.len(), a.systemic[0].len() + a.pulmonary[0].len() + 1);
    assert_eq!(oxygen.len(), 2);
    assert!(oxygen[0] > 0.9 && oxygen[1] < 0.1);
}

#[test]
fn shared_segments_preserve_every_route() {
    let a = Atlas::build();
    let b = blood::Blood::new(&a);
    let segments = &b.segments;
    // Route storage must stay far below the expanded (per-entry) geometry size.
    // Re-derived for the run-table (D-18): the run table reproduces the same
    // fragmented route-geometry sequence, so the per-route geometry contract is
    // verified by walking each route's runs instead of a per-entry route array.
    let total_entries: usize = segments.runs.iter().map(|r| r.len as usize).sum();
    let expanded_bytes = total_entries * size_of::<blood::Segment>();
    assert!(segments.storage_bytes() < expanded_bytes / 4);
    let mut k = 0;
    for i in 0..a.systemic.len().max(a.pulmonary.len()) {
        // Geometry indices this route references, in route order (via its runs).
        let geo = segments.route_geometry(i);
        let mut gi = 0;
        for route in [
            &a.systemic[i % a.systemic.len()],
            &a.pulmonary[(i * 137) % a.pulmonary.len()],
        ] {
            for (j, &id) in route.iter().enumerate() {
                let p = &a.parts[id];
                let gate = match p.kind {
                    Kind::Transit if j == 0 => 1.,
                    Kind::Transit => 2.,
                    _ => 0.,
                };
                for pair in p.points.windows(2) {
                    let delta = pair[1] - pair[0];
                    if delta.length() < 0.00001 {
                        continue;
                    }
                    let s = &segments.geometry[geo[gi]];
                    assert_eq!(s.data[3], id as f32);
                    assert_eq!(s.gate[0], gate);
                    assert_eq!(s.start, pair[0].extend(p.radius).to_array());
                    assert_eq!(s.delta[..3], delta.to_array());
                    gi += 1;
                    k += 1;
                }
            }
        }
        assert_eq!(gi, geo.len());
    }
    assert_eq!(k, total_entries);
}

#[test]
fn ecg_rate_edit_between_samples() {
    let mut sim = Sim::default();
    sim.params.hr = 60.;
    sim.beat.phase = 0.22;
    sim.tick(0.002);
    let before = sim.history.samples.clone();
    sim.params.hr = 120.;
    sim.tick(0.010);
    // At 4, 8 and 12 ms, the first 2 ms were still at 60 BPM.
    let samples = &sim.history.samples;
    assert!(samples.iter().take(HISTORY - 3).eq(before.iter().skip(3)));
    for (i, phase) in [0.226, 0.234, 0.242].into_iter().enumerate() {
        assert!((samples[HISTORY - 3 + i] - ecg(phase)).abs() < 0.00001);
    }
    let before = samples.clone();
    sim.params.hr = 45.;
    sim.tick(0.1);
    assert!(
        sim.history
            .samples
            .iter()
            .take(HISTORY - 25)
            .eq(before.iter().skip(25))
    );
}

#[test]
fn every_vessel_has_a_guide_on_a_closed_particle_route() {
    let a = Atlas::build();
    let blood = blood::Blood::new(&a);
    for (id, p) in a.parts.iter().enumerate().filter(|(_, p)| p.vessel()) {
        let c = blood.guide_at(id).unwrap();
        assert_eq!(c.data[2] as usize, id, "{}", p.name);
        // Re-derived for the run-table (D-18): state is [offset, progress, run,
        // route_id]; the guide's route closure is checked via the route's first
        // and last run-referenced geometry segments.
        let [_, _, run_f, route_id_f] = c.state;
        let run = run_f as usize;
        let route_id = route_id_f as usize;
        let rec = blood.segments.routes[route_id];
        assert!(
            rec.first_run as usize <= run && run < rec.first_run as usize + rec.run_count as usize
        );
        let first_run = &blood.segments.runs[rec.first_run as usize];
        let start = &blood.segments.geometry[first_run.base as usize];
        let last_rec = &blood.segments.runs[rec.first_run as usize + rec.run_count as usize - 1];
        let last = &blood.segments.geometry[last_rec.base as usize + last_rec.len as usize - 1];
        for i in 0..3 {
            assert!((start.start[i] - last.start[i] - last.delta[i]).abs() < 0.0001);
        }
    }
}
