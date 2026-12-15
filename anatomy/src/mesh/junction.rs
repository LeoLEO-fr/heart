//! Sew the open rims of all vessels incident on a flow junction. The temporary
//! sphere is used only to choose triangle indices. No spheres or end caps are
//! drawn. The patch and the tubes reference exactly the same moving vertices.
use super::*;
use glam::{DVec3, Quat};

#[derive(Clone, Copy, Default)]
pub(super) struct Tube {
    pub first: usize,
    pub last: usize,
    pub sides: usize,
    pub stride: usize,
}

#[derive(Clone, Copy)]
struct Mouth {
    id: Id,
    end: bool,
    dir: Vec3, // from the junction into this vessel
}

impl Mouth {
    fn new(a: &Atlas, id: Id, end: bool) -> Self {
        let p = &a.parts[id].points;
        let n = p.len();
        let delta = if end {
            p[n - 2] - p[n - 1]
        } else {
            p[1] - p[0]
        };
        Self {
            id,
            end,
            dir: delta.normalize(),
        }
    }
    fn base(self, t: Tube) -> usize {
        if self.end { t.last } else { t.first }
    }
}

pub(super) fn sew(mesh: &mut Mesh, atlas: &Atlas, tubes: &[Tube]) {
    // Traverse *ends*, not whole vessels. In particular two distinct vessels
    // crossing at the same coordinate must never acquire a common wall.
    let mut seen = vec![[false; 2]; atlas.parts.len()];
    let mut mouths = Vec::new();
    for (id, p) in atlas.parts.iter().enumerate() {
        if !p.vessel() || seen[id][1] {
            continue;
        }
        mouths.clear();
        mouths.push(Mouth::new(atlas, id, true));
        seen[id][1] = true;
        let mut i = 0;
        while i < mouths.len() {
            let m = mouths[i];
            let connections = &atlas.links[m.id];
            let next = if m.end {
                &connections.downstream
            } else {
                &connections.upstream
            };
            for &j in next {
                if atlas.parts[j].vessel() && !seen[j][usize::from(!m.end)] {
                    seen[j][usize::from(!m.end)] = true;
                    mouths.push(Mouth::new(atlas, j, !m.end));
                }
            }
            i += 1;
        }
        // Chamber/valve interfaces terminate inside the heart.
        if mouths.len() > 1 {
            stitch(mesh, atlas, tubes, &mouths);
        }
    }
}

fn stitch(mesh: &mut Mesh, a: &Atlas, tubes: &[Tube], mouths: &[Mouth]) {
    let radius = mouths
        .iter()
        .map(|m| a.parts[m.id].radius)
        .fold(0., f32::max);
    let bend = if let [left, right] = mouths {
        let p = &a.parts[left.id];
        let q = &a.parts[right.id];
        // Join comparable calibres along a quadratic bend. A very unequal
        // pair instead uses the longer taper of a branch connection.
        let min = p.radius.min(q.radius);
        (min > 0.65 * radius && left.dir.dot(right.dir) < 0.45).then_some((
            (min * 1.65).min(p.length.min(q.length) * 0.43),
            (p.radius + q.radius) * 0.48,
        ))
    } else {
        None
    };
    let mut rims = Vec::with_capacity(mouths.iter().map(|m| tubes[m.id].sides).sum());
    for (i, &m) in mouths.iter().enumerate() {
        let tube = tubes[m.id];
        let part = &a.parts[m.id];
        let base = m.base(tube);
        // Give the bend room to turn. Ease the displacement back to zero
        // over adjacent rings, preserving the original centerline anchors.
        let nearest = mouths
            .iter()
            .enumerate()
            .filter(|(j, _)| i != *j)
            .map(|(_, other)| m.dir.as_dvec3().angle_between(other.dir.as_dvec3()))
            .fold(std::f64::consts::PI, f64::min);
        let setback =
            (radius * if mouths.len() == 2 { 0.64 } else { 0.95 }).min(part.length * 0.22);
        let center = Vec3::from_slice(&mesh.vertices[base].anchor);
        // Map each rim onto a distinct spherical cap. The angle bound keeps
        // even nearly parallel branches disjoint during triangulation.
        let angle = (0.46 * nearest).min((part.radius as f64).atan2(setback as f64));
        let axis = m.dir.as_dvec3().normalize();
        let (sin, cos) = angle.sin_cos();
        for j in 0..tube.sides {
            let index = base + if m.end { tube.sides - 1 - j } else { j };
            let v = &mesh.vertices[index];
            let r = (Vec3::from_slice(&v.position) - center).as_dvec3();
            let radial = (r - axis * axis.dot(r)).normalize();
            rims.push(Point {
                p: axis * cos + radial * sin,
                id: m.id,
                index: index as u32,
            });
        }
        shape_end(
            mesh,
            tube,
            m,
            setback,
            bend.map(|(span, r)| (span, r, mouths[1 - i].dir)),
        );
    }
    bridge(&mut mesh.indices, &rims, tubes[mouths[0].id].sides);
}

// Move only the terminal rings, leaving the particle paths and motion
// anchors intact. The two transition regions each occupy less than half
// of their tube, including on the short branches of the aortic arch.
fn shape_end(mesh: &mut Mesh, tube: Tube, m: Mouth, setback: f32, bend: Option<(f32, f32, Vec3)>) {
    let count = (tube.last - tube.first) / tube.stride;
    let span = bend.map_or(setback * 2.2, |(span, _, _)| span);
    let mut distance = 0.;
    let mut prev = Vec3::from_slice(&mesh.vertices[m.base(tube)].anchor);
    for j in 0..=count {
        let k = tube.first + (if m.end { count - j } else { j }) * tube.stride;
        let anchor = Vec3::from_slice(&mesh.vertices[k].anchor);
        distance += prev.distance(anchor);
        prev = anchor;
        let t = distance / span;
        if t >= 1. {
            break;
        }
        let ring = &mut mesh.vertices[k..k + tube.stride];
        if let Some((_, common_radius, other)) = bend {
            // A quadratic Bézier with its control point at the junction.
            // Stop short of the midpoint so the strip between rims has
            // positive width. Turn the wall normals with the centreline.
            let b = 0.44 * (1. - t);
            let c = 1. - b;
            let offset = (m.dir * c * c + other * b * b) * span - m.dir * distance;
            let tangent = (m.dir * c - other * b).normalize();
            let rotate = Quat::from_rotation_arc(m.dir, tangent);
            for vertex in ring {
                let radial = rotate * (Vec3::from_slice(&vertex.position) - anchor);
                let normal = rotate * Vec3::from_slice(&vertex.normal);
                let unit = radial.normalize();
                let p = anchor + offset + (unit * common_radius).lerp(radial, t);
                vertex.position[..3].copy_from_slice(&p.to_array());
                vertex.normal[..3].copy_from_slice(&unit.lerp(normal, t).normalize().to_array());
            }
        } else {
            let shift = m.dir * (setback * (1. - t));
            for vertex in ring {
                let p = Vec3::from_slice(&vertex.position) + shift;
                vertex.position[..3].copy_from_slice(&p.to_array());
            }
        }
    }
}

struct Point {
    p: DVec3,
    id: Id,
    index: u32,
}

// Incremental convex hull of disjoint rim circles. The first rim is already
// an exposed face, so seed the remaining hull with a cone from the next rim.
// Removing the other planar caps leaves a single patch with one hole per tube.
fn bridge(indices: &mut Vec<u32>, pts: &[Point], first: usize) {
    let mut faces = Vec::with_capacity(2 * pts.len());
    for i in 0..first {
        faces.push([(i + 1) % first, i, first]);
    }
    let mut horizon = Vec::new();
    for k in first + 1..pts.len() {
        horizon.clear();
        faces.retain(|&[a, b, c]| {
            let origin = pts[a].p;
            let normal = (pts[b].p - origin).cross(pts[c].p - origin);
            if normal.dot(pts[k].p - origin) <= 1e-15 {
                return true;
            }
            // Edges shared by two visible triangles are interior to the
            // removed patch. Only the oriented boundary needs new faces.
            for [u, v] in [[a, b], [b, c], [c, a]] {
                if let Some(i) = horizon.iter().position(|&e| e == [v, u]) {
                    horizon.swap_remove(i);
                } else {
                    horizon.push([u, v]);
                }
            }
            false
        });
        faces.extend(horizon.iter().map(|&[a, b]| [a, b, k]));
    }
    for [a, b, c] in faces {
        if pts[a].id != pts[b].id || pts[a].id != pts[c].id {
            indices.extend([pts[a].index, pts[b].index, pts[c].index]);
        }
    }
}
