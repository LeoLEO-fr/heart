use super::*;
mod junction;
use bytemuck::{Pod, Zeroable};
use std::f32::consts::{PI, TAU};
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 4], // xyz, material
    pub normal: [f32; 4],   // xyz, oxygen
    pub anchor: [f32; 4],   // xyz, motion weight or nominal vessel radius
    pub meta: [f32; 4],     // part, circuit, u, v
}
#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}
impl Mesh {
    // Shared parametric tessellator. Derivatives also capture the deformation
    // of non-spherical organ surfaces and biconcave cell profiles.
    fn surface(
        &mut self,
        grid: [usize; 2],
        tag: (Id, u8, f32, f32),
        f: impl Fn(f32, f32) -> (Vec3, Vec3, f32),
    ) {
        let (id, circuit, mat, oxygen) = tag;
        let [nx, ny] = grid;
        // Exact capacity: grid size is known upfront — (nx+1)*(ny+1) vertices,
        // 6 indices per quad cell where i * j > 0 (nx * ny cells). Mirrors the
        // build loop exactly. reserve_exact avoids compounding on the mesh vec
        // that accumulates across surface() calls. Capacity only.
        self.vertices.reserve_exact((nx + 1) * (ny + 1));
        self.indices.reserve_exact(nx * ny * 6);
        let base = self.vertices.len() as u32;
        for i in 0..=ny {
            let y = i as f32 / ny as f32;
            for j in 0..=nx {
                let x = j as f32 / nx as f32;
                let (p, a, weight) = f(x, y);
                let u = x.clamp(0.001, 0.999);
                let w = y.clamp(0.001, 0.999);
                let dx = f(u + 0.0005, w).0 - f(u - 0.0005, w).0;
                let dy = f(u, w + 0.0005).0 - f(u, w - 0.0005).0;
                let n = dx.cross(dy).normalize_or_zero();
                self.vertices.push(Vertex {
                    position: p.extend(mat).to_array(),
                    normal: n.extend(oxygen).to_array(),
                    anchor: a.extend(weight).to_array(),
                    meta: [id as f32, circuit as f32, x, y],
                });
                if i * j > 0 {
                    let k = base + (i * (nx + 1) + j) as u32;
                    let h = k - nx as u32 - 1;
                    self.indices.extend([h - 1, h, k, k, k - 1, h - 1]);
                }
            }
        }
    }
    fn tube(&mut self, id: Id, p: &Part, detail: bool, realistic: bool) -> junction::Tube {
        let n = if p.radius > 0.3 {
            if detail { 22 } else { 10 }
        } else if detail {
            8
        } else {
            5
        };
        let n = if realistic && detail {
            if p.radius > 0.3 {
                40
            } else if p.radius > 0.10 {
                16
            } else {
                8
            }
        } else {
            n
        };
        // Duplicate the UV seam so interpolation never spans the whole circumference.
        let ring = n + usize::from(realistic);
        let pts = &p.points;
        // Preserve the exact flow centerline. A transported frame keeps elliptical
        // venous sections and the longitudinal wall texture aligned around bends.
        let material = if realistic {
            match p.kind {
                Artery => 13.,
                Vein => 14.,
                _ => 15.,
            }
        } else {
            0.
        };
        let mut length = 0.;
        let mut previous = pts[0];
        let mut u = (pts[1] - pts[0]).normalize().any_orthonormal_vector();
        let stride = if detail { 1 } else { 3 };
        let base = self.vertices.len();
        for (i, k) in (0..pts.len() - 1)
            .step_by(stride)
            .chain([pts.len() - 1])
            .enumerate()
        {
            let tangent = (pts[(k + 1).min(pts.len() - 1)] - pts[k.saturating_sub(1)])
                .try_normalize()
                .unwrap_or(Vec3::Y);
            let w = tangent
                .cross(u)
                .try_normalize()
                .unwrap_or_else(|| tangent.any_orthonormal_vector());
            u = w.cross(tangent);
            let t = k as f32 / (pts.len() - 1) as f32;
            length += pts[k].distance(previous);
            previous = pts[k];
            let margin = if k + 1 == pts.len() {
                0.
            } else {
                length.min((p.length - length).abs())
            };
            let (r, flatten) = if realistic {
                let distal = if p.kind == Vein { 1. - t } else { t };
                let taper = if p.kind == Bed {
                    1.
                } else {
                    1. - 0.13 * distal
                };
                let flare = 0.065 * (-margin / (1.2 * p.radius)).exp();
                let flatten = if p.kind == Vein {
                    0.87 + 0.055 * (length * 0.8).sin()
                } else {
                    1.
                };
                (p.radius * (taper + flare), flatten)
            } else {
                (p.radius * (1. - 0.08 * t), 1.)
            };
            for j in 0..ring {
                let x = j as f32 / n as f32;
                // Keep both copies of the texture seam bit-identical.
                let angle = if j == n { 0. } else { x * TAU };
                let (sin, cos) = angle.sin_cos();
                let radial = u * cos + w * sin * flatten;
                let norm = if flatten == 1. {
                    radial
                } else {
                    (u * cos + w * sin / flatten).normalize()
                };
                let wall = if realistic {
                    1. + 0.017 * (3. * angle + length * 0.71).cos()
                        + 0.011 * (5. * angle - length).sin()
                } else {
                    1.
                };
                self.vertices.push(Vertex {
                    position: (pts[k] + radial * (r * wall)).extend(material).to_array(),
                    normal: norm.extend(p.oxygen_at(t)).to_array(),
                    anchor: pts[k].extend(p.radius).to_array(),
                    meta: [
                        id as f32,
                        p.circuit as f32,
                        x,
                        if realistic { margin } else { t },
                    ],
                });
                if i > 0 && j < n {
                    let a = (base + i * ring + j) as u32;
                    let b = (base + i * ring + (j + 1) % ring) as u32;
                    let d = ring as u32;
                    self.indices.extend([a - d, b - d, b, b, a, a - d]);
                }
            }
        }
        junction::Tube {
            first: base,
            last: self.vertices.len() - ring,
            sides: n,
            stride: ring,
        }
    }
    pub fn vessels(a: &Atlas, detail: bool) -> Self {
        Self::network_mesh(a, detail, false)
    }
    pub fn realistic_vessels(a: &Atlas, detail: bool) -> Self {
        Self::network_mesh(a, detail, true)
    }
    fn network_mesh(a: &Atlas, detail: bool, realistic: bool) -> Self {
        let mut m = Self::default();
        // Pre-compute the exact total vertex/index capacity for every vessel
        // tube using the SAME ring/step selection as tube(), then reserve once.
        // A single upfront reserve_exact avoids the per-tube realloc growth
        // (per-tube reserve on this accumulating mesh is O(n^2) copying). The
        // sew() bridge appends indices afterwards and may grow the index vec
        // once; vertex count is exact so no vertex realloc occurs.
        let mut est_v = 0usize;
        let mut est_i = 0usize;
        for p in a.parts.iter().filter(|p| p.vessel()) {
            let n = if p.radius > 0.3 {
                if detail { 22 } else { 10 }
            } else if detail {
                8
            } else {
                5
            };
            let n = if realistic && detail {
                if p.radius > 0.3 {
                    40
                } else if p.radius > 0.10 {
                    16
                } else {
                    8
                }
            } else {
                n
            };
            let ring = n + usize::from(realistic);
            let stride = if detail { 1 } else { 3 };
            let steps = (p.points.len() - 1).div_ceil(stride) + 1;
            est_v += steps * ring;
            est_i += (steps - 1) * n * 6;
        }
        m.vertices.reserve_exact(est_v);
        m.indices.reserve_exact(est_i);
        let mut tubes = vec![junction::Tube::default(); a.parts.len()];
        for (id, p) in a.parts.iter().enumerate() {
            if p.vessel() {
                tubes[id] = m.tube(id, p, detail, realistic);
            }
        }
        junction::sew(&mut m, a, &tubes);
        m
    }
    pub fn heart(a: &Atlas, section: bool) -> Self {
        let mut m = Self::heart_shell(section);
        m.add_chambers(a, section);
        m
    }
    pub fn heart_shell(section: bool) -> Self {
        let mut m = Self::default();
        // Common epicardial envelope. The long axis tilts inferiorly
        // towards patient left and tapers into the ventricular apex.
        m.surface([96, 72], (LV, 0, 1., 1.), |x, y| {
            let t = if section { PI + x * PI } else { TAU * x };
            let lat = (y - 0.5) * PI;
            let h = lat.sin();
            let waist = 1. - 0.08 * (-((h - 0.14) / 0.12).powi(2)).exp();
            let width = lat.cos().max(0.).powf(0.82) * (1. + 0.22 * h) * waist;
            let groove = 0.36 * (-((t - 1.42 + 0.18 * h) / 0.10).powi(2)).exp();
            let center = v(1.05, -1.34, 0.42);
            let pos = center
                + v(
                    5.78 * width * t.cos() - 2.35 * h + 1.12 * h * h,
                    5.48 * h,
                    4.14 * width * t.sin() - groove,
                );
            (pos, center, 0.7)
        });
        m
    }
    pub fn heart_interior(a: &Atlas) -> Self {
        let mut m = Self::default();
        m.add_chambers(a, true);
        m
    }
    fn add_chambers(&mut self, a: &Atlas, section: bool) {
        let m = self;
        if section {
            // The plane through the septum sits behind the open cavities.
            m.surface([32, 24], (LV, 0, 3., 1.), |x, y| {
                let center = v(0.62, 0., -2.85);
                (
                    center + v(2.85 * (TAU * x).cos() * y, 3.8 * (TAU * x).sin() * y, 0.),
                    center,
                    0.7,
                )
            });
        }
        for (id, p) in a.parts[..4].iter().enumerate() {
            let vent = p.kind == Ventricle;
            let inner = match id {
                LV => 0.62,
                RV => 0.81,
                _ => 0.87,
            };
            let shape = |ang: f32, lat: f32, scale: f32| {
                let mut q = v(ang.cos() * lat.cos(), lat.sin(), ang.sin() * lat.cos());
                if vent {
                    q.x *= 1. + q.y * 0.24;
                    q.z *= 1. + q.y * 0.21;
                    q.x -= q.y * if id == LV { 0.38 } else { 0.55 };
                } else {
                    q.x -= q.y * 0.16;
                }
                q *= 1. + 0.023 * (ang * 3. + lat * 4.).sin() * lat.cos();
                p.center + p.axes * q * scale
            };
            for layer in 0..if section { 3 } else { 1 } {
                m.surface(
                    [72, 44],
                    (id, p.circuit, 1. + layer as f32, p.oxygen),
                    |x, y| {
                        let mut pos = if layer == 2 {
                            let t = TAU * x;
                            shape(
                                if t.cos() > 0. { 0. } else { PI },
                                t.sin().asin(),
                                inner + y * (1. - inner),
                            )
                        } else {
                            let angle = if section { PI + x * PI } else { x * TAU };
                            let lat = (y - 0.5) * PI;
                            let ridge = (angle * 18. + lat * 5.).sin() * (lat * 12.).cos();
                            shape(
                                angle,
                                lat,
                                if layer == 0 {
                                    1.
                                } else {
                                    inner + 0.045 * ridge
                                },
                            )
                        };
                        if !section {
                            pos = p.center + (pos - p.center) * 0.92;
                        }
                        (pos, p.center, 1.)
                    },
                );
            }
        }
        // Annuli and hinged cusps, with separate mitral and tricuspid leaflet counts.
        for (id, p) in a.parts.iter().enumerate().take(8).skip(4) {
            let tag = (id, p.circuit, 4., p.oxygen);
            if section && p.kind == Inlet {
                for j in 0..10 {
                    let t = TAU * (j as f32 + 0.5) / 10.;
                    let x = if t.cos() > 0. { 1. } else { -1. };
                    let start = p.center + v(t.cos() * 1.08, -0.79, t.sin() * 0.92);
                    let end = p.center + v(x * 1.03 + 0.49, -2.62, -0.3);
                    let (u, w) = (start - end).normalize().any_orthonormal_pair();
                    m.surface([6, 5], tag, |f, h| {
                        let radius = 0.023 + 0.11 * h.powi(6);
                        let pos = start.lerp(end, h)
                            + (u * (TAU * f).cos() + w * (TAU * f).sin()) * radius;
                        (pos, pos, 0.)
                    });
                }
            }
            m.surface([48, 10], tag, |x, y| {
                let rad = v(
                    (TAU * x).cos(),
                    if id >= 6 { -1.65 * (TAU * x).sin() } else { 0. },
                    (TAU * x).sin(),
                ) * p.axes;
                let pos = p.center
                    + rad * (1. + 0.085 * (y * TAU).cos())
                    + Vec3::Y * 0.105 * (y * TAU).sin();
                (pos, p.center, 0.)
            });
            let n = if id == MITRAL { 2 } else { 3 };
            for j in 0..n {
                m.surface([24, 12], tag, |x, y| {
                    let t = TAU * (j as f32 + x) / n as f32 + 0.4;
                    let hinge = p.center
                        + v(t.cos(), if id >= 6 { -1.65 * t.sin() } else { 0. }, t.sin()) * p.axes;
                    (
                        hinge.lerp(p.center, y) + Vec3::Y * 0.18 * (x * PI).sin() * y,
                        hinge,
                        y,
                    )
                });
            }
        }
    }
    pub fn reference(a: &Atlas) -> Self {
        let mut m = Self::default();
        for (id, p) in a.parts.iter().enumerate().take(10).skip(8) {
            let s = p.center.x.signum();
            m.surface([72, 56], (id, 2, 5., 0.5), |x, y| {
                let t = x * TAU;
                let h = (y - 0.5) * PI;
                let r = h.cos().powi(2).max(0.).powf(0.32) * (1. - h.sin() * 0.32);
                let mut q = v(t.cos() * r, h.sin(), t.sin() * r);
                let medial = (-s * q.x).max(0.);
                q.x += s * (medial * 0.28 + 0.22 * (1. - q.y * q.y) - q.y * 0.16);
                q.y += q.z * 0.14 + 0.14 * r * r * (1. - q.y);
                if s > 0. {
                    q.x += 0.36 * medial * q.z.max(0.)
                }
                (p.center + q * p.axes, p.center, 0.)
            });
        }
        // Lofted reference surfaces, (height, half width, depth, lateral offset, anterior offset).
        let mut loft = |s: f32, rows: &[(f32, f32, f32, f32, f32)]| {
            let spine = smooth(
                &rows
                    .iter()
                    .map(|&(y, _, _, x, z)| v(x * s, y, z))
                    .collect::<Vec<_>>(),
            );
            let radii = smooth(
                &rows
                    .iter()
                    .map(|&(y, w, d, _, _)| v(w, y, d))
                    .collect::<Vec<_>>(),
            );
            // Use the same normalised interpolation for the spine and radius profiles.
            let interp = |pts: &[Vec3], y: f32| {
                let k = y * (pts.len() - 1) as f32;
                let i = k as usize;
                pts[i].lerp(pts[(i + 1).min(pts.len() - 1)], k.fract())
            };
            m.surface([52, rows.len() * 10], (0, 0, 6., 0.), |x, y| {
                let center = interp(&spine, y);
                let r = interp(&radii, y);
                (
                    center + v((x * TAU).cos() * r.x, 0., (x * TAU).sin() * r.z),
                    center,
                    0.,
                )
            });
        };
        loft(
            0.,
            &[
                (-51., 0., 0., 0., 0.),
                (-46., 14., 9., 0., 0.),
                (-38., 16., 11., 0., 0.),
                (-23., 14., 9., 0., 0.),
                (-8., 17., 11., 0., 0.),
                (5., 19., 11., 0., 0.),
                (12., 18., 8., 0., 0.),
                (16., 8., 6., 0., 0.),
                (20., 6., 6., 0., 0.),
                (24., 6., 6., 0., 1.),
                (28., 8., 10., 0., 1.),
                (36., 9., 10., 0., 0.),
                (42., 7., 8., 0., 0.),
                (45., 0., 0., 0., 0.),
            ],
        );
        for s in [-1., 1.] {
            loft(
                s,
                &[
                    (-60., 0., 0., 38., 5.),
                    (-55., 5., 2., 37., 5.),
                    (-46., 3., 2., 36., 4.),
                    (-32., 4., 4., 32., 2.),
                    (-21., 3.7, 3.8, 28., 1.),
                    (-5., 5., 5., 24., 0.),
                    (8., 6., 6., 20., 0.),
                    (13., 0., 0., 18., 0.),
                ],
            );
            loft(
                s,
                &[
                    (-125., 0., 0., 9., 6.),
                    (-123., 5., 10., 9., 6.),
                    (-117., 3., 4., 9., 1.),
                    (-99., 5., 5., 8., 0.),
                    (-85., 5., 5., 8., 0.),
                    (-58., 8., 9., 9., 0.),
                    (-44., 8., 8., 8., 0.),
                    (-39., 0., 0., 8., 0.),
                ],
            );
        }
        m
    }
    pub fn cell(detail: bool) -> Self {
        let mut m = Self::default();
        m.surface(
            if detail { [32, 22] } else { [7, 4] },
            (0, 0, 7., 0.),
            |x, y| {
                let t = TAU * x;
                let h = (y - 0.5) * PI;
                let r = h.cos();
                let z = h.sin() * (0.115 + 0.78 * r * r - 0.39 * r.powi(4));
                (v(r * t.cos(), r * t.sin(), z), Vec3::ZERO, 0.)
            },
        );
        m
    }
    pub fn micro() -> Self {
        let mut m = Self::default();
        for layer in 0..4 {
            m.surface([96, 128], (0, 0, 8. + layer as f32, 0.), |x, y| {
                let t = if layer < 2 {
                    x * PI + PI
                } else {
                    (layer - 2) as f32 * PI
                };
                let r = match layer {
                    0 => 2.,
                    1 => 2.38,
                    _ => 2. + x * 0.38,
                };
                let pos = v((y - 0.5) * 30., t.cos() * r, t.sin() * r);
                (pos, Vec3::X * pos.x, 0.)
            });
        }
        m
    }
}
