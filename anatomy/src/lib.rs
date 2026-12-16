//! Coordinates are centimetres. +X is patient left, +Y superior, +Z anterior.
mod graph;
pub use graph::Connections;
mod mesh;
mod network;
mod terms;
use glam::Vec3;
pub use glam::vec3 as v;
pub use mesh::{Mesh, Vertex};
pub use terms::{VesselTerm, vessel};
pub type Id = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Atrium,
    Ventricle,
    Inlet,
    Outlet,
    Lung,
    Artery,
    Vein,
    Bed,
    Transit,
}
use Kind::*;
#[derive(Clone)]
pub struct Part {
    /// Anatomical term shared by homologous structures.
    pub name: String,
    pub side: &'static str,
    pub code: &'static str,
    pub info: &'static str,
    pub direction: &'static str,
    pub kind: Kind,
    pub circuit: u8,
    pub oxygen: f32,
    pub gas_exchange: bool,
    pub center: Vec3,
    pub axes: Vec3,
    pub points: Vec<Vec3>,
    pub radius: f32,
    pub length: f32,
}
impl Part {
    pub fn vessel(&self) -> bool {
        matches!(self.kind, Artery | Vein | Bed)
    }
    pub fn oxygen_at(&self, t: f32) -> f32 {
        if self.gas_exchange {
            self.oxygen + (if self.circuit == 2 { 1. } else { 0. } - self.oxygen) * t
        } else {
            self.oxygen
        }
    }
}
#[derive(Default)]
pub struct Atlas {
    pub parts: Vec<Part>,
    pub links: Vec<Connections>,
    pub systemic: Vec<Vec<Id>>,
    pub pulmonary: Vec<Vec<Id>>,
}
pub const RA: usize = 0;
pub const RV: usize = 1;
pub const LA: usize = 2;
pub const LV: usize = 3;
pub const TRICUSPID: usize = 4;
pub const MITRAL: usize = 5;
pub const PULMONIC: usize = 6;
pub const AORTIC: usize = 7;
pub const RIGHT_LUNG: usize = 8;
pub const LEFT_LUNG: usize = 9;
pub const AORTA: usize = 11;

impl Atlas {
    pub fn build() -> Self {
        let mut a = Self::default();
        for (name, kind, circuit, oxygen, center, axes, info, direction) in [
            (
                "Right atrium",
                Atrium,
                1,
                0.,
                v(-2.6, 1.3, 1.),
                v(2.55, 2.4, 2.4),
                "Collects oxygen-poor blood from the body and completes ventricular filling with an atrial contraction.",
                "Venae cavae → tricuspid valve",
            ),
            (
                "Right ventricle",
                Ventricle,
                2,
                0.,
                v(-1.35, -2.55, 1.4),
                v(2.8, 2.65, 2.55),
                "The thinner-walled anterior pump drives blood into the low-pressure pulmonary circulation.",
                "Tricuspid → pulmonary valve",
            ),
            (
                "Left atrium",
                Atrium,
                2,
                1.,
                v(2.65, 1.55, -0.8),
                v(2.35, 2.35, 2.45),
                "A posterior chamber that receives oxygenated blood from both lungs.",
                "Pulmonary veins → mitral valve",
            ),
            (
                "Left ventricle",
                Ventricle,
                1,
                1.,
                v(3.55, -3., -0.15),
                v(2.65, 3.55, 2.7),
                "The thick muscular wall generates pressure to send oxygen-rich blood throughout the body.",
                "Mitral → aortic valve",
            ),
            (
                "Tricuspid valve",
                Inlet,
                1,
                0.,
                v(-2., -0.65, 1.3),
                v(1.48, 0.28, 1.42),
                "Three leaflets close during ventricular systole to prevent backflow to the right atrium.",
                "Right atrium → right ventricle",
            ),
            (
                "Mitral valve",
                Inlet,
                2,
                1.,
                v(3., -0.5, -0.3),
                v(1.44, 0.28, 1.38),
                "Two leaflets separate the left chambers and seal during ventricular contraction.",
                "Left atrium → left ventricle",
            ),
            (
                "Pulmonary valve",
                Outlet,
                2,
                0.,
                v(-0.45, 0.45, 3.1),
                v(0.99, 0.27, 0.99),
                "Semilunar cusps allow ejection into the pulmonary trunk and close during relaxation.",
                "Right ventricle → pulmonary trunk",
            ),
            (
                "Aortic valve",
                Outlet,
                1,
                1.,
                v(1.35, 0.6, 1.65),
                v(0.98, 0.27, 0.98),
                "Semilunar cusps open during ejection and prevent return of blood from the aorta.",
                "Left ventricle → aorta",
            ),
            (
                "Right lung",
                Lung,
                2,
                0.5,
                v(-9.8, 1., -2.),
                v(6.7, 11.9, 7.8),
                "Three lobes surround a branching vascular bed where oxygen diffuses into blood and carbon dioxide leaves.",
                "Pulmonary artery → pulmonary veins",
            ),
            (
                "Left lung",
                Lung,
                2,
                0.5,
                v(10., 1.4, -2.2),
                v(6.25, 11.55, 7.45),
                "Two lobes with a cardiac notch accommodate the heart. Gas exchange occurs around alveoli.",
                "Pulmonary artery → pulmonary veins",
            ),
        ] {
            a.parts.push(Part {
                name: name.into(),
                side: "",
                code: "",
                info,
                direction,
                kind,
                circuit,
                oxygen,
                gas_exchange: false,
                center,
                axes,
                points: vec![],
                radius: 0.,
                length: 0.,
            })
        }
        a.network();
        a.index_routes();
        a
    }
    /// Look up an anatomical term across sides and subdivisions.
    pub fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = Id> + 'a {
        self.parts
            .iter()
            .enumerate()
            .filter_map(move |(id, p)| (p.name == name).then_some(id))
    }
    pub fn unique(&self, name: &str) -> Option<Id> {
        let mut ids = self.named(name);
        let id = ids.next()?;
        ids.next().is_none().then_some(id)
    }
    /// +X is the patient's left. Choose the closest match on the requested side.
    pub fn ipsilateral(&self, name: &str, reference: Id) -> Option<Id> {
        let origin = self.parts.get(reference)?.center;
        let distance = |id: &Id| self.parts[*id].center.distance_squared(origin);
        self.named(name)
            .filter(|&id| self.parts[id].center.x * origin.x > 0.)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

fn smooth(nodes: &[Vec3]) -> Vec<Vec3> {
    let Some(&last) = nodes.last() else {
        return Vec::new();
    };
    // Pre-pass: sum the exact per-segment counts the loop below pushes (same
    // distance/ceil/clamp expression), so pts never grows by push. Capacity
    // only — len/values unchanged; +1 for the final pts.push(last).
    let total: usize = (0..nodes.len() - 1)
        .map(|i| {
            (nodes[i].distance(nodes[i + 1]) * 2.5)
                .ceil()
                .clamp(5., 30.) as usize
        })
        .sum();
    let mut pts = Vec::with_capacity(total + 1);
    for i in 0..nodes.len() - 1 {
        let a = nodes[i];
        let b = nodes[i + 1];
        let m = (b - nodes[i.saturating_sub(1)]) * 0.5;
        let n = (nodes[(i + 2).min(nodes.len() - 1)] - a) * 0.5;
        let count = (a.distance(b) * 2.5).ceil().clamp(5., 30.) as usize;
        for j in 0..count {
            let t = j as f32 / count as f32;
            pts.push(a + (m + ((b - a) * 3. - m * 2. - n + ((a - b) * 2. + m + n) * t) * t) * t);
        }
    }
    pts.push(last);
    pts
}

#[test]
fn smooth_short_paths() {
    assert!(smooth(&[]).is_empty());
    assert_eq!(smooth(&[Vec3::Y]), [Vec3::Y]);
    let line = smooth(&[Vec3::ZERO, Vec3::X]);
    assert_eq!(line.first(), Some(&Vec3::ZERO));
    assert_eq!(line.last(), Some(&Vec3::X));
}
