//! Grab3D's CC0 exterior. The asset is embedded so the desktop app stays offline.
use anatomy::{Mesh, Vertex};
use glam::Vec3;
use image::RgbaImage;
use std::sync::OnceLock;
use tracing::debug;
use wgpu::*;

const CUTAWAY: &[u8] = include_bytes!("../assets/cutaway.glb");
const HEART: &[u8] = include_bytes!("../assets/human-heart.glb");

// Approximate chamber and valve landmarks for the one-piece Grab3D cutaway.
// Same order as RA, RV, LA, LV, tricuspid, mitral, pulmonary, aortic in anatomy.
// xyz in atlas cm, w is the picking radius.
pub const LANDMARKS: [[f32; 4]; 8] = [
    [-2.25, 1.45, 1.35, 1.55],
    [-1.65, -2.9, 2.25, 1.65],
    [2.65, 1.45, 1.45, 1.45],
    [2.1, -2.9, 2.4, 1.7],
    [-2.15, -0.5, 1.98, 0.8],
    [2.32, -0.05, 2.48, 0.85],
    [0.85, 1.94, 2.08, 0.72],
    [-0.51, 3.55, 1.82, 0.72],
];

fn vertex(xyz: [f32; 3], normal: [f32; 3], uv: [f32; 2], section: bool) -> Vertex {
    // GLB metres, Y up. Uniform scale aligns the apex and vessel roots to
    // the teaching atlas. Taper motion to zero at the great vessels.
    let p = if section {
        Vec3::from(xyz) * 125. + Vec3::new(0.6, -7.5, 0.)
    } else {
        Vec3::from(xyz) * 115. + Vec3::new(0.8, -7., 0.35)
    };
    let center = Vec3::new(0.6, 0.25, 0.35);
    let chamber = match (p.y > 0., p.x > 0.7) {
        (true, false) => anatomy::RA,
        (true, true) => anatomy::LA,
        (false, false) => anatomy::RV,
        (false, true) => anatomy::LV,
    };
    Vertex {
        position: p.extend(12.).to_array(),
        normal: Vec3::from(normal).extend(0.).to_array(),
        anchor: center.extend(1.).to_array(),
        meta: [chamber as f32, 0., uv[0], uv[1]],
    }
}
fn parse(bytes: &'static [u8]) -> (gltf::Document, &'static [u8]) {
    let glb = gltf::Glb::from_slice(bytes).expect("embedded heart GLB");
    let std::borrow::Cow::Borrowed(bin) = glb.bin.unwrap() else {
        unreachable!()
    };
    let doc =
        gltf::Document::from_json(gltf::json::deserialize::from_slice(&glb.json).unwrap()).unwrap();
    (doc, bin)
}
fn decode(doc: &gltf::Document, bin: &[u8], section: bool) -> Mesh {
    let primitive = doc.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|_| Some(bin));
    let vertices = reader
        .read_positions()
        .unwrap()
        .zip(reader.read_normals().unwrap())
        .zip(reader.read_tex_coords(0).unwrap().into_f32())
        .map(|((p, n), uv)| vertex(p, n, uv, section))
        .collect();
    let indices = reader.read_indices().unwrap().into_u32().collect();
    Mesh { vertices, indices }
}
pub fn overview() -> Mesh {
    let (doc, bin) = parse(include_bytes!("../assets/overview.glb"));
    decode(&doc, bin, false)
}
fn maps(doc: &gltf::Document, bin: &'static [u8]) -> [&'static [u8]; 3] {
    let material = doc.materials().next().unwrap();
    let pbr = material.pbr_metallic_roughness();
    let textures = [
        pbr.base_color_texture().unwrap().texture(),
        material.normal_texture().unwrap().texture(),
        pbr.metallic_roughness_texture().unwrap().texture(),
    ];
    textures.map(|t| {
        let gltf::image::Source::View { view, .. } = t.source().source() else {
            unreachable!()
        };
        &bin[view.offset()..view.offset() + view.length()]
    })
}

// ---- Memoized decode results (D-13: memoization ONLY — no pre-build, no
// background thread). Inputs are &'static [u8] consts, so caches hold the SAME
// deterministic results as the uncached parse with no lifetime games. Mesh is
// not Clone; cache hits reconstruct the two Vecs (Copy-element memcpy). GPU
// upload (q.write_texture) stays per-call — caching covers PARSE/DECODE work.
static HEART_FULL: OnceLock<(Mesh, [&'static [u8]; 3])> = OnceLock::new();
static CUTAWAY_FULL: OnceLock<(Mesh, [&'static [u8]; 3])> = OnceLock::new();
static CUTAWAY_MEDIUM: OnceLock<Mesh> = OnceLock::new();
static OVERVIEW_MESH: OnceLock<Mesh> = OnceLock::new();
static HIGH_HEART_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new();
static HIGH_CUTAWAY_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new();
static CUT_MEDIUM_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new();
static OVERVIEW_PIXELS: OnceLock<[RgbaImage; 3]> = OnceLock::new();

fn mesh_clone(m: &Mesh) -> Mesh {
    Mesh {
        vertices: m.vertices.clone(),
        indices: m.indices.clone(),
    }
}

fn decode_jpeg(jpeg: &[u8]) -> RgbaImage {
    image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)
        .unwrap()
        .into_rgba8()
}

fn upload_texture(d: &Device, q: &Queue, pixels: &RgbaImage) -> TextureView {
    let size = Extent3d {
        width: pixels.width(),
        height: pixels.height(),
        depth_or_array_layers: 1,
    };
    let texture = d.create_texture(&TextureDescriptor {
        label: Some("Grab3D heart material"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    q.write_texture(
        texture.as_image_copy(),
        pixels.as_raw(),
        TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(size.width * 4),
            rows_per_image: None,
        },
        size,
    );
    texture.create_view(&Default::default())
}

fn heart_full() -> &'static (Mesh, [&'static [u8]; 3]) {
    HEART_FULL.get_or_init(|| {
        let (doc, bin) = parse(HEART);
        (decode(&doc, bin, false), maps(&doc, bin))
    })
}

fn cutaway_full() -> &'static (Mesh, [&'static [u8]; 3]) {
    CUTAWAY_FULL.get_or_init(|| {
        let (doc, bin) = parse(CUTAWAY);
        (decode(&doc, bin, true), maps(&doc, bin))
    })
}

fn cutaway_medium_mesh() -> &'static Mesh {
    CUTAWAY_MEDIUM.get_or_init(|| {
        let (doc, bin) = parse(include_bytes!("../assets/cutaway-medium.glb"));
        decode(&doc, bin, true)
    })
}

fn overview_mesh() -> &'static Mesh {
    OVERVIEW_MESH.get_or_init(|| {
        let (doc, bin) = parse(include_bytes!("../assets/overview.glb"));
        decode(&doc, bin, false)
    })
}

/// Public decode entry point for the asset_decode bench (D-13 instrument).
/// Memoized full-detail HEART parse+decode+maps; cache hits reconstruct the
/// mesh Vecs (memcpy) instead of re-parsing. Same entry point before/after.
pub fn decode_path() -> (Mesh, [&'static [u8]; 3]) {
    let cached = heart_full();
    (mesh_clone(&cached.0), cached.1)
}

pub fn load(
    d: &Device,
    q: &Queue,
    a: &anatomy::Atlas,
    level: crate::realism::Realism,
    section: bool,
) -> (Mesh, [TextureView; 3]) {
    use crate::realism::Realism;
    if level == Realism::Low {
        // The shared shader requires texture bindings even for untextured geometry.
        let blank = d.create_texture(&TextureDescriptor {
            label: Some("Unused heart bindings"),
            size: Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        return (
            Mesh::heart(a, false),
            std::array::from_fn(|_| blank.create_view(&Default::default())),
        );
    }
    let (mesh, pixels): (Mesh, &[RgbaImage]) = if level == Realism::High {
        if section {
            let cached = cutaway_full();
            let px: &[RgbaImage] = HIGH_CUTAWAY_PIXELS.get_or_init(|| cached.1.map(decode_jpeg));
            (mesh_clone(&cached.0), px)
        } else {
            let cached = heart_full();
            let px: &[RgbaImage] = HIGH_HEART_PIXELS.get_or_init(|| cached.1.map(decode_jpeg));
            (mesh_clone(&cached.0), px)
        }
    } else if section {
        let px: &[RgbaImage] = CUT_MEDIUM_PIXELS.get_or_init(|| {
            [
                decode_jpeg(include_bytes!("../assets/cut-color.jpg").as_slice()),
                decode_jpeg(include_bytes!("../assets/cut-normal.jpg").as_slice()),
                decode_jpeg(include_bytes!("../assets/cut-surface.jpg").as_slice()),
            ]
        });
        (mesh_clone(cutaway_medium_mesh()), px)
    } else {
        let px: &[RgbaImage] = OVERVIEW_PIXELS.get_or_init(|| {
            [
                decode_jpeg(include_bytes!("../assets/color.jpg").as_slice()),
                decode_jpeg(include_bytes!("../assets/normal.jpg").as_slice()),
                decode_jpeg(include_bytes!("../assets/surface.jpg").as_slice()),
            ]
        });
        (mesh_clone(overview_mesh()), px)
    };
    let textures: [TextureView; 3] = std::array::from_fn(|i| upload_texture(d, q, &pixels[i]));
    debug!(
        realism = level.name(),
        section,
        retained_bytes = retained_bytes(),
        "exterior assets loaded"
    );
    (mesh, textures)
}

#[test]
fn full_detail_asset() {
    let (doc, bin) = parse(HEART);
    let mesh = decode(&doc, bin, false);
    let maps = maps(&doc, bin);
    let low = overview();
    assert!(low.indices.len() > 30000 && low.indices.len() < mesh.indices.len() / 5);
    assert_eq!(mesh.indices.len(), 800_000 * 3);
    assert!(
        mesh.indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len())
    );
    assert!(maps.iter().all(|b| b.starts_with(&[0xff, 0xd8])));
}

#[test]
fn cutaway_assets() {
    for (bytes, triangles) in [
        (CUTAWAY, 799_999),
        (
            include_bytes!("../assets/cutaway-medium.glb").as_slice(),
            55_999,
        ),
    ] {
        let (doc, bin) = parse(bytes);
        let mesh = decode(&doc, bin, true);
        assert_eq!(mesh.indices.len(), 3 * triangles);
        assert!(
            mesh.indices
                .iter()
                .all(|&i| (i as usize) < mesh.vertices.len())
        );
        assert!(
            mesh.vertices
                .iter()
                .all(|v| v.position[3] == 12. && v.meta[2].is_finite() && v.meta[3].is_finite())
        );
        if triangles == 799_999 {
            assert!(
                maps(&doc, bin)
                    .iter()
                    .all(|img| img.starts_with(&[0xff, 0xd8]))
            );
        }
    }
}

/// Deterministic retained-cache bytes (blood.rs storage_bytes pattern):
/// populated OnceLock slots × their exact sizes. Complements RSS — answers
/// WHICH caches are populated without wall-clock or allocator introspection.
pub fn retained_bytes() -> usize {
    let mut bytes = 0;
    if let Some((mesh, _)) = HEART_FULL.get() {
        bytes += mesh_bytes(mesh);
    }
    if let Some((mesh, _)) = CUTAWAY_FULL.get() {
        bytes += mesh_bytes(mesh);
    }
    if let Some(mesh) = CUTAWAY_MEDIUM.get() {
        bytes += mesh_bytes(mesh);
    }
    if let Some(mesh) = OVERVIEW_MESH.get() {
        bytes += mesh_bytes(mesh);
    }
    for pixels in [
        &HIGH_HEART_PIXELS,
        &HIGH_CUTAWAY_PIXELS,
        &CUT_MEDIUM_PIXELS,
        &OVERVIEW_PIXELS,
    ] {
        if let Some(images) = pixels.get() {
            bytes += images.iter().map(pixel_bytes).sum::<usize>();
        }
    }
    bytes
}

fn mesh_bytes(m: &Mesh) -> usize {
    m.vertices.len() * size_of::<Vertex>() + m.indices.len() * size_of::<u32>()
}

fn pixel_bytes(img: &RgbaImage) -> usize {
    img.width() as usize * img.height() as usize * 4
}

/// T1 RED gate (consolidated, order-safe — populates the cache statics in a
/// controlled sequence so parallel cargo-test runs never race on them): pixel
/// retention must be ACTIVE-variant-only. The current never-evictable OnceLock
/// design retains BOTH High variants once both are visited (384 MiB
/// coexistence), so the active-only assertion FAILS until the evictable
/// PixelCache table lands. GREEN re-expresses it against that table.
#[test]
fn pixel_retention_is_active_variant_only() {
    let heart = heart_full();
    let heart_px = HIGH_HEART_PIXELS.get_or_init(|| heart.1.map(decode_jpeg));
    let cut = cutaway_full();
    let cut_px = HIGH_CUTAWAY_PIXELS.get_or_init(|| cut.1.map(decode_jpeg));
    let sum = |imgs: &[RgbaImage]| imgs.iter().map(pixel_bytes).sum::<usize>();
    let one_set = sum(heart_px);
    assert_eq!(one_set, 3 * 4096 * 4096 * 4); // 192 MiB per High variant (arithmetic)
    // DESIRED: only the active variant's pixels are retained (192 MiB), never
    // the 384 MiB both-variant coexistence. FAILS on the OnceLock design.
    assert_eq!(sum(heart_px) + sum(cut_px), one_set);
}
