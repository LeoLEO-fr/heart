//! Fitted CC0 internal tissue, sharing the cutaway's original texture maps.
//! The derivative GLBs are already in atlas cm, unlike the two source assets.
use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(super) const FULL: &[u8] = include_bytes!("../../assets/interior.glb");
const MEDIUM: &[u8] = include_bytes!("../../assets/interior-medium.glb");
// One index buffer serves both views. The prefix contains complete faces
// behind the external wall. The section draws the entire continuous mesh.
struct Tissue {
    mesh: Mesh,
    fitted_indices: u32,
}

#[cfg(not(target_arch = "wasm32"))]
static FULL_MESH: OnceLock<Tissue> = OnceLock::new();
static MEDIUM_MESH: OnceLock<Tissue> = OnceLock::new();

fn decode(bytes: &'static [u8]) -> Tissue {
    let (doc, bin) = parse(bytes);
    let primitive = doc.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|_| Some(bin));
    let mut fitted = Vec::new();
    let vertices = reader
        .read_positions()
        .unwrap()
        .zip(reader.read_normals().unwrap())
        .zip(reader.read_tex_coords(0).unwrap().into_f32())
        .zip(
            reader
                .read_colors(0)
                .expect("baked tissue attributes")
                .into_rgb_f32(),
        )
        .map(|(((p, n), uv), [visibility, leaflet, inside])| {
            fitted.push(inside > 0.5);
            let part = if p[1] > -0.5 {
                if p[0] > 0.7 { anatomy::LA } else { anatomy::RA }
            } else if p[0] > 0.7 {
                anatomy::LV
            } else {
                anatomy::RV
            };
            Vertex {
                position: Vec3::from(p).extend(16.).to_array(),
                normal: Vec3::from(n).extend(visibility).to_array(),
                // Same anchor and deformation as the 800K exterior.
                anchor: [0.6, 0.25, 0.35, leaflet],
                meta: [part as f32, 0., uv[0], uv[1]],
            }
        })
        .collect();
    let mut indices: Vec<_> = reader.read_indices().unwrap().into_u32().collect();
    let (triangles, remainder) = indices.as_chunks_mut::<3>();
    assert!(remainder.is_empty());
    let mut count = 0;
    for i in 0..triangles.len() {
        if triangles[i].iter().all(|&v| fitted[v as usize]) {
            triangles.swap(i, count);
            count += 1;
        }
    }
    Tissue {
        mesh: Mesh { vertices, indices },
        fitted_indices: (count * 3) as u32,
    }
}

pub fn load(
    d: &Device,
    q: &Queue,
    level: crate::realism::Realism,
) -> (Mesh, u32, [TextureView; 3]) {
    use crate::realism::Realism;
    let (mesh, pixels) = match level {
        #[cfg(target_arch = "wasm32")]
        Realism::High => {
            let source = &crate::web::detail::assets().interior;
            let (doc, bin) = parse(source);
            let tissue = decode(source);
            return (
                tissue.mesh,
                tissue.fitted_indices,
                web_maps(d, q, &doc, bin, true),
            );
        }
        #[cfg(not(target_arch = "wasm32"))]
        Realism::High => (
            FULL_MESH.get_or_init(|| decode(FULL)),
            HIGH_CUTAWAY_PIXELS.get_or_init(|| {
                let (doc, bin) = parse(FULL);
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
        mesh_clone(&mesh.mesh),
        mesh.fitted_indices,
        pixels.each_ref().map(|p| upload_texture(d, q, p)),
    )
}

pub(super) fn retained_bytes() -> usize {
    let medium = MEDIUM_MESH.get().map_or(0, |t| mesh_bytes(&t.mesh));
    #[cfg(not(target_arch = "wasm32"))]
    let full = FULL_MESH.get().map_or(0, |t| mesh_bytes(&t.mesh));
    #[cfg(target_arch = "wasm32")]
    let full = 0;
    medium + full
}

#[cfg(test)]
pub(super) fn cache_full_for_test() -> usize {
    mesh_bytes(&FULL_MESH.get_or_init(|| decode(FULL)).mesh)
}

#[test]
fn fitted_anatomy_uses_atlas_coordinates_and_source_uvs() {
    let recipe: gltf::json::Value =
        gltf::json::deserialize::from_slice(include_bytes!("../../assets/interior.json")).unwrap();
    assert_eq!(recipe["triangles"]["interior"], 799_999);
    for (bytes, key) in [(FULL, "interior"), (MEDIUM, "medium")] {
        let triangles = recipe["triangles"][key].as_u64().unwrap() as usize;
        let tissue = decode(bytes);
        let mesh = tissue.mesh;
        let fitted = tissue.fitted_indices as usize;
        assert_eq!(
            fitted,
            recipe["closed_triangles"][key].as_u64().unwrap() as usize * 3
        );
        assert!(fitted > mesh.indices.len() / 4 && fitted < mesh.indices.len());
        assert!(mesh.vertices.iter().any(|v| v.normal[3] < 0.4));
        assert!(mesh.vertices.iter().any(|v| v.normal[3] > 0.95));
        for landmark in &LANDMARKS[4..] {
            let center = Vec3::from_slice(landmark);
            assert!(
                mesh.vertices.iter().any(|v| v.anchor[3] > 0.45
                    && Vec3::from_slice(&v.position).distance(center) < landmark[3]),
                "missing leaflet near {center}"
            );
        }
        assert_eq!(mesh.indices.len(), triangles * 3);
        assert!(
            mesh.indices
                .iter()
                .all(|&i| (i as usize) < mesh.vertices.len())
        );
        let mut seam_weights = std::collections::HashMap::new();
        for v in &mesh.vertices {
            // Different texture coordinates can share a physical point.
            // Independent cusp displacement there would tear a moving valve.
            let point = v.position.map(f32::to_bits);
            if let Some(weight) = seam_weights.insert(point, v.anchor[3]) {
                assert_eq!(weight, v.anchor[3]);
            }
            assert!(
                v.position
                    .iter()
                    .chain(&v.normal)
                    .chain(&v.meta)
                    .all(|x| x.is_finite())
            );
            assert_eq!(v.position[3], 16.);
            assert!((0. ..=1.).contains(&v.normal[3]));
            assert!((0. ..=1.).contains(&v.anchor[3]));
            // Catch applying the source's metre-to-cm placement twice.
            assert!((-5. ..6.5).contains(&v.position[0]));
            assert!((-7. ..7.).contains(&v.position[1]));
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
