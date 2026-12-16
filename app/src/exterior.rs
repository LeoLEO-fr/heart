//! Grab3D's CC0 exterior. The asset is embedded so the desktop app stays offline.
use anatomy::{Mesh, Vertex};
use glam::Vec3;
use crate::realism::Realism;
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
// T1: the four pixel caches are NOT OnceLock anymore. The never-evictable
// HIGH_*_PIXELS / CUT_MEDIUM_PIXELS / OVERVIEW_PIXELS statics are replaced by
// an active-variant-only evictable table hosted on Gpu (renderer.rs) — visiting
// both High variants no longer coexists 384 MiB of RgbaImage. Mesh OnceLocks
// stay as-is (mesh eviction is wave 3, 05-03).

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

/// The ACTIVE variant's decoded pixels (T1). Keyed on (Realism, cutaway) — the
/// same identity pair Model uses (renderer.rs) — never on UI mode (modes 0/2
/// share the non-cutaway set). Hosted on Gpu (single render thread) so eviction
/// needs no lock: the vessels Option-slot precedent (renderer.rs:193/:401-404).
pub struct PixelCache {
    key: (Realism, bool),
    images: [RgbaImage; 3],
}

/// Build-on-first-use keyed pixel set (vessels get_or_insert_with shape). A key
/// mismatch DROPS the previous variant's images (eviction) and decodes the new
/// one; a key match reuses without re-decoding. Called only from load() on the
/// render thread — lock-free (PATTERNS Pitfall 2 is moot on this route).
fn pixel_set(key: (Realism, bool), table: &mut Option<PixelCache>) -> &[RgbaImage; 3] {
    let matches = table.as_ref().is_some_and(|cache| cache.key == key);
    if !matches {
        *table = Some(PixelCache {
            key,
            images: decode_variant_pixels(key),
        });
    }
    &table.as_ref().expect("pixel set just stored").images
}

/// Decode the three material maps for one variant. Low never reaches here —
/// load() returns blank 1×1 textures first (Pitfall 5).
fn decode_variant_pixels(key: (Realism, bool)) -> [RgbaImage; 3] {
    match key {
        (Realism::High, true) => cutaway_full().1.map(decode_jpeg),
        (Realism::High, false) => heart_full().1.map(decode_jpeg),
        (Realism::Medium, true) => [
            decode_jpeg(include_bytes!("../assets/cut-color.jpg").as_slice()),
            decode_jpeg(include_bytes!("../assets/cut-normal.jpg").as_slice()),
            decode_jpeg(include_bytes!("../assets/cut-surface.jpg").as_slice()),
        ],
        (Realism::Medium, false) => [
            decode_jpeg(include_bytes!("../assets/color.jpg").as_slice()),
            decode_jpeg(include_bytes!("../assets/normal.jpg").as_slice()),
            decode_jpeg(include_bytes!("../assets/surface.jpg").as_slice()),
        ],
        (Realism::Low, _) => unreachable!("Low variant uses blank textures, no pixel set"),
    }
}

/// Select the variant's mesh + pixel set (pure CPU, no GPU). Low yields the
/// procedural mesh and NO pixel set (blank textures are created by load()).
/// Pixel sets go through the evictable table (T1): only the active variant's
/// pixels are retained.
fn variant_assets<'t>(
    a: &anatomy::Atlas,
    level: Realism,
    section: bool,
    pixels: &'t mut Option<PixelCache>,
) -> (Mesh, Option<&'t [RgbaImage; 3]>) {
    match level {
        Realism::Low => (Mesh::heart(a, false), None),
        Realism::High if section => {
            let cached = cutaway_full();
            (mesh_clone(&cached.0), Some(pixel_set((level, section), pixels)))
        }
        Realism::High => {
            let cached = heart_full();
            (mesh_clone(&cached.0), Some(pixel_set((level, section), pixels)))
        }
        Realism::Medium if section => (
            mesh_clone(cutaway_medium_mesh()),
            Some(pixel_set((level, section), pixels)),
        ),
        Realism::Medium => (
            mesh_clone(overview_mesh()),
            Some(pixel_set((level, section), pixels)),
        ),
    }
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
    level: Realism,
    section: bool,
    pixels: &mut Option<PixelCache>,
) -> (Mesh, [TextureView; 3]) {
    let (mesh, px) = variant_assets(a, level, section, pixels);
    let Some(px) = px else {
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
            mesh,
            std::array::from_fn(|_| blank.create_view(&Default::default())),
        );
    };
    let textures: [TextureView; 3] = std::array::from_fn(|i| upload_texture(d, q, &px[i]));
    debug!(
        realism = level.name(),
        section,
        retained_bytes = retained_bytes(pixels.as_ref()),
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
/// populated mesh OnceLock slots × their exact sizes PLUS the ACTIVE pixel
/// table (T1 — only the active variant's pixels are retained; the four
/// never-evictable pixel OnceLocks are gone). Complements RSS — answers WHICH
/// caches are populated without wall-clock or allocator introspection.
pub fn retained_bytes(pixels: Option<&PixelCache>) -> usize {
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
    if let Some(cache) = pixels {
        bytes += cache.images.iter().map(pixel_bytes).sum::<usize>();
    }
    bytes
}

fn mesh_bytes(m: &Mesh) -> usize {
    m.vertices.len() * size_of::<Vertex>() + m.indices.len() * size_of::<u32>()
}

fn pixel_bytes(img: &RgbaImage) -> usize {
    img.width() as usize * img.height() as usize * 4
}

/// T1 GREEN: pixel retention is ACTIVE-variant-only (consolidated, order-safe —
/// the pixel table is a LOCAL variable and the mesh statics are populated in a
/// controlled sequence, so parallel cargo-test runs never race on shared state).
#[test]
fn pixel_retention_is_active_variant_only() {
    use crate::realism::Realism;
    let mut table: Option<PixelCache> = None;
    let one_set = 3 * 4096 * 4096 * 4; // 192 MiB per High variant

    // Variant A (High heart): build; retained pixels = one set (192 MiB).
    let a = pixel_set((Realism::High, false), &mut table);
    assert_eq!(a.iter().map(pixel_bytes).sum::<usize>(), one_set);
    assert_eq!(table.as_ref().unwrap().key, (Realism::High, false));

    // Switch to variant B (High cutaway): A's set is DROPPED — retained pixels
    // reflect ONLY the active variant (B), never the 384 MiB coexistence.
    let b = pixel_set((Realism::High, true), &mut table);
    assert_eq!(b.iter().map(pixel_bytes).sum::<usize>(), one_set);
    assert_eq!(table.as_ref().unwrap().key, (Realism::High, true));
    assert_eq!(
        table.as_ref().unwrap().images.iter().map(pixel_bytes).sum::<usize>(),
        one_set // 192 MiB active-only, NOT 384 MiB coexistence
    );

    // Key match reuses without re-decoding (same stored set, same key).
    let reuse = pixel_set((Realism::High, true), &mut table);
    assert_eq!(reuse.iter().map(pixel_bytes).sum::<usize>(), one_set);
    assert_eq!(table.as_ref().unwrap().key, (Realism::High, true));

    // Low variant: NO pixel set populated (Pitfall 5) — blank textures only.
    let atlas = anatomy::Atlas::build();
    let mut low: Option<PixelCache> = None;
    let (_, low_px) = variant_assets(&atlas, Realism::Low, false, &mut low);
    assert!(low_px.is_none());
    assert!(low.is_none());
    let (_, low_cut) = variant_assets(&atlas, Realism::Low, true, &mut low);
    assert!(low_cut.is_none());
    assert!(low.is_none());

    // retained_bytes() aggregate: populated mesh slots + ACTIVE pixels only.
    // pixel_set populated HEART_FULL + CUTAWAY_FULL meshes above.
    let heart_mesh = mesh_bytes(&HEART_FULL.get().unwrap().0);
    let cut_mesh = mesh_bytes(&CUTAWAY_FULL.get().unwrap().0);
    let active_pixels =
        table.as_ref().unwrap().images.iter().map(pixel_bytes).sum::<usize>();
    assert_eq!(retained_bytes(table.as_ref()), heart_mesh + cut_mesh + active_pixels);
    assert_eq!(active_pixels, one_set); // pixels active-only, not coexisting
}
