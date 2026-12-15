//! Export resting meshes for Blender with a separate cutaway and cell.
use anatomy::{Atlas, Mesh};
use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Result, Write};
use std::path::Path;

fn write_obj(a: &Atlas, path: &Path, meshes: &[Mesh]) -> Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    writeln!(
        writer,
        "# Pulse Atlas, centimetres, +Y superior\nmtllib atlas.mtl"
    )?;
    let names: Vec<_> = (0..a.parts.len())
        .map(|i| a.label(i, |s| s).replace(" · ", "_").replace('#', ""))
        .collect();
    let mut base = 1;
    for m in meshes {
        for v in &m.vertices {
            let [x, y, z, _] = v.position;
            writeln!(writer, "v {x:.6} {y:.6} {z:.6}")?;
        }
        let mut last = None;
        for face in m.indices.as_chunks::<3>().0 {
            let v = m.vertices[face[0] as usize];
            let material = v.position[3] as u32;
            let id = v.meta[0] as usize;
            let (name, mat) = match material {
                5 => (&names[id][..], "Lung"),
                6 => ("Reference", "Reference"),
                7 => ("Erythrocyte", "Rich"),
                8.. => ("Lumen", "Muscle"),
                1 | 3 => ("Myocardium", "Muscle"),
                4 => (&names[id][..], "Valve"),
                _ => (
                    &names[id][..],
                    if v.normal[3] > 0.5 { "Rich" } else { "Poor" },
                ),
            };
            if last != Some((name, mat)) {
                writeln!(writer, "g {}\nusemtl {mat}", name.replace(' ', "_"))?;
                last = Some((name, mat));
            }
            writeln!(
                writer,
                "f {} {} {}",
                base + face[0],
                base + face[1],
                base + face[2]
            )?;
        }
        base += m.vertices.len() as u32;
    }
    writer.flush()
}
fn main() -> Result<()> {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/atlas".into());
    let dir = Path::new(&out);
    create_dir_all(dir)?;
    let a = Atlas::build();
    let mut mtl = File::create(dir.join("atlas.mtl"))?;
    for (name, kd, d) in [
        ("Rich", "0.9 0.06 0.08", 1.),
        ("Poor", "0.03 0.23 0.90", 1.),
        ("Muscle", "0.70 0.12 0.10", 1.),
        ("Valve", "0.94 0.64 0.27", 1.),
        ("Lung", "0.4 0.6 0.7", 0.17),
        ("Reference", "0.2 0.55 0.72", 0.08),
    ] {
        writeln!(mtl, "newmtl {name}\nKd {kd}\nd {d}")?;
    }
    write_obj(
        &a,
        &dir.join("body.obj"),
        &[
            Mesh::heart(&a, false),
            Mesh::vessels(&a, true),
            Mesh::reference(&a),
        ],
    )?;
    write_obj(&a, &dir.join("heart.obj"), &[Mesh::heart(&a, true)])?;
    write_obj(&a, &dir.join("cell.obj"), &[Mesh::cell(true)])?;
    write_obj(&a, &dir.join("lumen.obj"), &[Mesh::micro()])
}
