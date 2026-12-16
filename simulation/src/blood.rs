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
    pub state: [f32; 4], // segment index, segment progress, first, end
}
/// A route is a contiguous range of indices into shared vessel geometry.
/// Cell state stores positions in the route array on both CPU and GPU.
#[derive(Default)]
pub struct Segments {
    pub geometry: Vec<Segment>,
    pub routes: Vec<u32>,
}
impl Segments {
    pub fn storage_bytes(&self) -> usize {
        size_of_val(self.geometry.as_slice()) + size_of_val(self.routes.as_slice())
    }
}
impl std::ops::Index<usize> for Segments {
    type Output = Segment;
    #[inline]
    fn index(&self, i: usize) -> &Segment {
        &self.geometry[self.routes[i] as usize]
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
            let first = segments.routes.len();
            let sys = &a.systemic[i % a.systemic.len()];
            let pulm = &a.pulmonary[(i * stride) % a.pulmonary.len()];
            for route in [sys, pulm] {
                for (j, &id) in route.iter().enumerate() {
                    if let Some(range) = &ranges[id] {
                        segments.routes.extend(range.clone());
                        continue;
                    }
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
                    let range = start..segments.geometry.len() as u32;
                    segments.routes.extend(range.clone());
                    ranges[id] = Some(range);
                }
            }
            let end = segments.routes.len();
            // Save one entry point per structure, referencing a closed GPU route.
            // Reuse the shared geometry rather than searching particles per frame.
            let mut cursor = first;
            for &id in sys.iter().chain(pulm) {
                let len = ranges[id].as_ref().unwrap().len();
                if guides[id].is_none() {
                    let mut guide = Cell {
                        state: [(cursor + len / 2) as f32, 0., first as f32, end as f32],
                        ..Cell::zeroed()
                    };
                    guide.advance(&segments, [0.; 4]);
                    guides[id] = Some(guide);
                }
                cursor += len;
            }
            let duration = (first..end).map(|k| segments[k].delta[3]).sum::<f32>();
            let count = (duration * 0.68).ceil() as usize;
            let mut k = first;
            let mut time = 0.;
            for j in 0..count {
                let t = duration * (j as f32 + (i as f32 * 0.618034).fract()) / count as f32;
                while k + 1 < end && time + segments[k].delta[3] < t {
                    time += segments[k].delta[3];
                    k += 1
                }
                let mut c = Cell {
                    state: [
                        k as f32,
                        (t - time) / segments[k].delta[3],
                        first as f32,
                        end as f32,
                    ],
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
    pub fn advance(&mut self, segments: &Segments, flow: [f32; 4]) {
        let [mut dt, pulse, eject, fill] = flow;
        let [idx, mut t, first, end] = self.state;
        let mut k = idx as usize;
        while dt > 0. {
            let s = &segments[k];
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
            k += 1;
            if k >= end as usize {
                k = first as usize
            }
        }
        let s = &segments[k];
        self.state = [k as f32, t, first, end];
        self.pos = (Vec3::from_slice(&s.start) + Vec3::from_slice(&s.delta) * t)
            .extend((s.start[3] * 0.26).clamp(0.055, 0.19))
            .to_array();
        self.data = [s.data[0] + s.data[1] * t, s.data[2], s.data[3], s.gate[0]];
    }
}
