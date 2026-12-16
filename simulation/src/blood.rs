use anatomy::{Atlas, Kind, Part};

/// Illustrative centreline speeds (cm/s) and pulse transmission.
pub fn profile(p: &Part) -> (f32, f32) {
    match p.kind {
        Kind::Artery => (10. + 16. * p.radius, 0.85),
        Kind::Vein => (7. + 10. * p.radius, 0.14),
        Kind::Bed => (1.65, 0.03),
        _ => (0., 0.),
    }
}
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Segment {
    pub start: [f32; 4], // xyz, radius
    pub delta: [f32; 4], // displacement and reference travel time
    pub data: [f32; 4],  // oxygen, change, circuit, id
    pub gate: [f32; 4],  // valve group, pulsatility
}
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Cell {
    pub pos: [f32; 4],   // xyz, size
    pub data: [f32; 4],  // oxygen, circuit, id, transit
    pub state: [f32; 4], // run-local offset, segment progress, run index, route id
}
/// A contiguous run of geometry indices. Routes reference runs, not per-entry
/// geometry indices: the route array is fragmented into 30,116 maximal
/// contiguous runs, so a (base, len) run table replaces the 757,685-entry
/// per-entry indirection (~251 KB vs 3,030,740 B, ~91.7%) while reproducing
/// the exact same geometry sequence — particle positions are unchanged.
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Run {
    pub base: u32, // first geometry index of the run
    pub len: u32,  // number of geometry segments in the run
}
/// One route: its runs occupy the contiguous slice [first_run, first_run + run_count).
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Route {
    pub first_run: u32,
    pub run_count: u32,
}
#[derive(Default)]
pub struct Segments {
    pub geometry: Vec<Segment>,
    pub runs: Vec<Run>,
    pub routes: Vec<Route>,
}
impl Segments {
    pub fn storage_bytes(&self) -> usize {
        size_of_val(self.geometry.as_slice())
            + size_of_val(self.runs.as_slice())
            + size_of_val(self.routes.as_slice())
    }
    /// Geometry indices a route references, in route order (via its runs).
    pub fn route_geometry(&self, route_id: usize) -> Vec<usize> {
        let rec = self.routes[route_id];
        let mut v = Vec::with_capacity(rec.run_count as usize);
        for run in
            &self.runs[rec.first_run as usize..rec.first_run as usize + rec.run_count as usize]
        {
            for o in 0..run.len as usize {
                v.push(run.base as usize + o);
            }
        }
        v
    }
}
pub struct Blood {
    pub segments: Segments,
    pub seeds: Vec<Cell>,
    guides: Vec<Option<Cell>>,
}
impl Blood {
    pub fn new(a: &Atlas) -> Self {
        let mut segments = Segments::default();
        let mut ranges = vec![None::<std::ops::Range<u32>>; a.parts.len()];
        let mut seeds = Vec::new();
        let mut guides = vec![None; a.parts.len()];
        // 137 is prime. Fall back to consecutive routes if the atlas size
        // ever becomes a multiple of the stride, so no lung bed is skipped.
        let stride = if a.pulmonary.len().is_multiple_of(137) {
            1
        } else {
            137
        };
        let n = a.systemic.len().max(a.pulmonary.len());
        // Pre-pass: count exactly the segments the build loop below pushes —
        // same length filter (skip when length < 0.00001) and same
        // first-occurrence rule (ranges[id] starts as None) — so the reserve
        // is never under-sized and no realloc growth returns. Capacity only;
        // storage_bytes() (len-based) is unchanged.
        let mut est = 0;
        let mut built = vec![false; a.parts.len()];
        for i in 0..n {
            let sys = &a.systemic[i % a.systemic.len()];
            let pulm = &a.pulmonary[(i * stride) % a.pulmonary.len()];
            for route in [sys, pulm] {
                for &id in route.iter() {
                    if built[id] {
                        continue;
                    }
                    built[id] = true;
                    for pts in a.parts[id].points.windows(2) {
                        if (pts[1] - pts[0]).length() >= 0.00001 {
                            est += 1;
                        }
                    }
                }
            }
        }
        segments.geometry.reserve(est);
        for i in 0..n {
            let sys = &a.systemic[i % a.systemic.len()];
            let pulm = &a.pulmonary[(i * stride) % a.pulmonary.len()];
            // Build this route's runs. A run is a maximal contiguous geometry
            // span: a part range extends the current run when it starts exactly
            // where the run ends, otherwise it opens a new run. Runs are pushed
            // in route order, so route i owns the contiguous run slice
            // [first_run, first_run + run_count).
            let first_run = segments.runs.len() as u32;
            let mut runs_here = 0u32;
            let mut cur_base = 0u32;
            let mut cur_end = 0u32;
            let mut have = false;
            for route in [sys, pulm] {
                for (j, &id) in route.iter().enumerate() {
                    let range: std::ops::Range<u32> = match &ranges[id] {
                        Some(r) => r.clone(),
                        None => {
                            let start = segments.geometry.len() as u32;
                            let p = &a.parts[id];
                            let (speed, gate, pulse) = match p.kind {
                                Kind::Transit if j == 0 => (38., 1., 0.),
                                Kind::Transit => (26., 2., 0.),
                                _ => {
                                    let (speed, pulse) = profile(p);
                                    (speed, 0., pulse)
                                }
                            };
                            let steps = (p.points.len() - 1) as f32;
                            for (k, pts) in p.points.windows(2).enumerate() {
                                let d = pts[1] - pts[0];
                                let length = d.length();
                                if length < 0.00001 {
                                    continue;
                                }
                                let o = p.oxygen_at(k as f32 / steps);
                                let data = [
                                    o,
                                    p.oxygen_at((k + 1) as f32 / steps) - o,
                                    p.circuit as f32,
                                    id as f32,
                                ];
                                segments.geometry.push(Segment {
                                    start: pts[0].extend(p.radius).to_array(),
                                    delta: d.extend(length / speed).to_array(),
                                    data,
                                    gate: [gate, pulse, 0., 0.],
                                });
                            }
                            let r = start..segments.geometry.len() as u32;
                            ranges[id] = Some(r.clone());
                            r
                        }
                    };
                    if range.is_empty() {
                        continue;
                    }
                    if have && cur_end == range.start {
                        cur_end = range.end;
                    } else {
                        if have {
                            segments.runs.push(Run {
                                base: cur_base,
                                len: cur_end - cur_base,
                            });
                            runs_here += 1;
                        }
                        cur_base = range.start;
                        cur_end = range.end;
                        have = true;
                    }
                }
            }
            if have {
                segments.runs.push(Run {
                    base: cur_base,
                    len: cur_end - cur_base,
                });
                runs_here += 1;
            }
            segments.routes.push(Route {
                first_run,
                run_count: runs_here,
            });
            let route_id = segments.routes.len() - 1;
            // Save one entry point per structure, referencing a closed GPU route.
            // Reuse the shared geometry rather than searching particles per frame.
            let mut cursor = 0usize;
            for &id in sys.iter().chain(pulm) {
                let len = ranges[id].as_ref().unwrap().len();
                if guides[id].is_none() {
                    // Resolve route-slot (cursor + len / 2) to its run + offset.
                    let mut r = segments.routes[route_id].first_run as usize;
                    let mut rem = cursor + len / 2;
                    while rem >= segments.runs[r].len as usize {
                        rem -= segments.runs[r].len as usize;
                        r += 1;
                    }
                    let mut guide = Cell {
                        state: [rem as f32, 0., r as f32, route_id as f32],
                        ..Cell::zeroed()
                    };
                    guide.advance(&segments, [0.; 4]);
                    guides[id] = Some(guide);
                }
                cursor += len;
            }
            // Place seeds along the route by accumulated reference travel time,
            // walking the route's runs (same geometry sequence as before).
            let last_run = segments.routes[route_id].first_run as usize + runs_here as usize - 1;
            let mut duration = 0.;
            for rr in first_run as usize..=last_run {
                let run = &segments.runs[rr];
                for o in 0..run.len as usize {
                    duration += segments.geometry[run.base as usize + o].delta[3];
                }
            }
            let count = (duration * 0.68).ceil() as usize;
            let mut r = segments.routes[route_id].first_run as usize;
            let mut o = 0usize;
            let mut time = 0.;
            for j in 0..count {
                let t = duration * (j as f32 + (i as f32 * 0.618034).fract()) / count as f32;
                while !(r == last_run && o == segments.runs[r].len as usize - 1)
                    && time + segments.geometry[segments.runs[r].base as usize + o].delta[3] < t
                {
                    time += segments.geometry[segments.runs[r].base as usize + o].delta[3];
                    o += 1;
                    if o >= segments.runs[r].len as usize {
                        r += 1;
                        o = 0;
                    }
                }
                let s = &segments.geometry[segments.runs[r].base as usize + o];
                let mut c = Cell {
                    state: [o as f32, (t - time) / s.delta[3], r as f32, route_id as f32],
                    ..Cell::zeroed()
                };
                c.advance(&segments, [0.; 4]);
                seeds.push(c);
            }
        }
        Self {
            segments,
            seeds,
            guides,
        }
    }

    pub fn guide_at(&self, id: anatomy::Id) -> Option<Cell> {
        self.guides.get(id).copied().flatten()
    }
}
impl Cell {
    pub fn center(self) -> Vec3 {
        Vec3::from_slice(&self.pos)
    }
    // Keep in sync with flow.wgsl. The loop spends the remaining simulated
    // time crossing as many short segments as necessary without cutting bends.
    // State is run-local: [offset within the current run, progress, run index,
    // route id]. Crossing a run's last segment advances to the route's next run;
    // crossing the route's last run wraps back to its first run.
    pub fn advance(&mut self, segments: &Segments, flow: [f32; 4]) {
        let [mut dt, pulse, eject, fill] = flow;
        let [mut o, mut t, run, route_id] = self.state;
        let mut r = run as usize;
        let rec = segments.routes[route_id as usize];
        let first_run = rec.first_run as usize;
        let last_run = first_run + rec.run_count as usize - 1;
        while dt > 0. {
            let s = &segments.geometry[segments.runs[r].base as usize + o as usize];
            let rate = match s.gate[0] as u32 {
                1 => eject,
                2 => fill,
                _ => 1. + (pulse - 1.) * s.gate[1],
            };
            if rate <= 0. {
                break;
            }
            let duration = s.delta[3] / rate;
            if dt < (1. - t) * duration {
                t += dt / duration;
                break;
            }
            dt -= (1. - t) * duration;
            t = 0.;
            o += 1.;
            if o >= segments.runs[r].len as f32 {
                r = if r < last_run { r + 1 } else { first_run };
                o = 0.;
            }
        }
        let s = &segments.geometry[segments.runs[r].base as usize + o as usize];
        self.state = [o, t, r as f32, route_id];
        self.pos = (Vec3::from_slice(&s.start) + Vec3::from_slice(&s.delta) * t)
            .extend((s.start[3] * 0.26).clamp(0.055, 0.19))
            .to_array();
        self.data = [s.data[0] + s.data[1] * t, s.data[2], s.data[3], s.gate[0]];
    }
}
