//! Fitted CC0 internal tissue, sharing the cutaway's original texture maps.
//! The derivative GLBs are already in atlas cm, unlike the two source assets.
use super::*;

#[cfg(not(target_arch = "wasm32"))]
const FULL: &[u8] = include_bytes!("../../assets/interior.glb");
const MEDIUM: &[u8] = include_bytes!("../../assets/interior-medium.glb");
static FULL_MESH: OnceLock<Mesh> = OnceLock::new();
static MEDIUM_MESH: OnceLock<Mesh> = OnceLock::new();

fn decode(bytes: &'static [u8]) -> Mesh {
    let (doc, bin) = parse(bytes);
    let primitive = doc.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|_| Some(bin));
    let vertices = reader
        .read_positions()
        .unwrap()
        .zip(reader.read_normals().unwrap())
        .zip(reader.read_tex_coords(0).unwrap().into_f32())
        .map(|((p, n), uv)| {
            let part = if p[1] > -0.5 {
                if p[0] > 0.7 { anatomy::LA } else { anatomy::RA }
            } else if p[0] > 0.7 {
                anatomy::LV
            } else {
                anatomy::RV
            };
            Vertex {
                position: Vec3::from(p).extend(16.).to_array(),
                normal: Vec3::from(n).extend(0.).to_array(),
                // Same anchor and deformation as the 800K exterior.
                anchor: [0.6, 0.25, 0.35, 1.],
                meta: [part as f32, 0., uv[0], uv[1]],
            }
        })
        .collect();
    Mesh {
        vertices,
        indices: reader.read_indices().unwrap().into_u32().collect(),
    }
}

pub fn load(d: &Device, q: &Queue, level: crate::realism::Realism) -> (Mesh, [TextureView; 3]) {
    use crate::realism::Realism;
    let (mesh, pixels) = match level {
        #[cfg(target_arch = "wasm32")]
        Realism::High => {
            let source = &crate::web::detail::assets().interior;
            let (doc, bin) = parse(source);
            return (decode(source), web_maps(d, q, &doc, bin, true));
        }
        #[cfg(not(target_arch = "wasm32"))]
        Realism::High => (
            FULL_MESH.get_or_init(|| decode(FULL)),
            HIGH_CUTAWAY_PIXELS.get_or_init(|| {
                let (doc, bin) = parse(CUTAWAY);
                maps(&doc, bin).map(decode_jpeg)
            }),
        ),
        Realism::Medium => (
            MEDIUM_MESH.get_or_init(|| decode(MEDIUM)),
            medium_pixels(true),
        ),
        Realism::Low => unreachable!("Low uses the procedural heart interior"),
    };
    (
        mesh_clone(mesh),
        pixels.each_ref().map(|p| upload_texture(d, q, p)),
    )
}

pub(super) fn retained_bytes() -> usize {
    [&FULL_MESH, &MEDIUM_MESH]
        .into_iter()
        .filter_map(OnceLock::get)
        .map(mesh_bytes)
        .sum()
}

#[test]
fn fitted_anatomy_uses_atlas_coordinates_and_source_uvs() {
    for (bytes, triangles) in [(FULL, 285_685), (MEDIUM, 45_709)] {
        let mesh = decode(bytes);
        assert_eq!(mesh.indices.len(), triangles * 3);
        assert!(
            mesh.indices
                .iter()
                .all(|&i| (i as usize) < mesh.vertices.len())
        );
        for v in &mesh.vertices {
            assert!(
                v.position
                    .iter()
                    .chain(&v.normal)
                    .chain(&v.meta)
                    .all(|x| x.is_finite())
            );
            assert_eq!(v.position[3], 16.);
            // Catch applying the source's metre-to-cm placement twice.
            assert!((-5. ..6.5).contains(&v.position[0]));
            assert!((-7. ..3.5).contains(&v.position[1]));
            assert!((-3.6..4.3).contains(&v.position[2]));
            assert!(Vec3::from_slice(&v.normal).length() > 0.9);
        }
    }
}

#[test]
fn picking_landmarks_match_the_blender_recipe() {
    let recipe: gltf::json::Value =
        gltf::json::deserialize::from_slice(include_bytes!("../../assets/interior.json")).unwrap();
    for (i, landmark) in LANDMARKS.iter().enumerate() {
        for (axis, coordinate) in landmark[..3].iter().enumerate() {
            let expected = recipe["landmarks_cm"][i][axis].as_f64().unwrap() as f32;
            assert!((coordinate - expected).abs() < 0.00001);
        }
    }
    assert_eq!(recipe["fluid_domain"], false);
}
