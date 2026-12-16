//! Grab3D's CC0 exterior. The asset is embedded so the desktop app stays offline.
use anatomy::{Mesh, Vertex};
use glam::Vec3;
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

/// Public decode entry point for the asset_decode bench (D-13 instrument).
/// Times the full-detail HEART parse+decode+maps path. Task 1 lands this as the
/// UNcached path so the before-number is honest; Task 2 memoizes behind it.
pub fn decode_path() -> (Mesh, [&'static [u8]; 3]) {
    let (doc, bin) = parse(HEART);
    (decode(&doc, bin, false), maps(&doc, bin))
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
    let (mesh, images) = if level == Realism::High {
        let (doc, bin) = parse(if section { CUTAWAY } else { HEART });
        (decode(&doc, bin, section), maps(&doc, bin))
    } else if section {
        let (doc, bin) = parse(include_bytes!("../assets/cutaway-medium.glb"));
        (
            decode(&doc, bin, true),
            [
                include_bytes!("../assets/cut-color.jpg").as_slice(),
                include_bytes!("../assets/cut-normal.jpg").as_slice(),
                include_bytes!("../assets/cut-surface.jpg").as_slice(),
            ],
        )
    } else {
        (
            overview(),
            [
                include_bytes!("../assets/color.jpg").as_slice(),
                include_bytes!("../assets/normal.jpg").as_slice(),
                include_bytes!("../assets/surface.jpg").as_slice(),
            ],
        )
    };
    let textures = images.map(|jpeg| {
        let pixels = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)
            .unwrap()
            .into_rgba8();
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
    });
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
