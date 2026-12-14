use anatomy::*;
#[test]
fn topology_and_exchange() {
    let a = Atlas::build();
    let mut used = std::collections::HashSet::new();
    for (routes, from, to, oxygen) in [(&a.systemic, LV, RV, 1.), (&a.pulmonary, RV, LV, 0.)] {
        assert!(!routes.is_empty());
        for route in routes {
            let mut last = a.parts[from].center;
            let mut o = oxygen;
            let mut beds = 0;
            for id in route {
                used.insert(*id);
                let p = &a.parts[*id];
                assert!(
                    last.distance(p.points[0]) < 0.0001,
                    "gap before {} {:?} {:?}",
                    p.name,
                    last,
                    p.points[0]
                );
                assert!(p.radius > 0. && p.length > 0.);
                assert_eq!(o, p.oxygen, "oxygen discontinuity in {}", p.name);
                last = *p.points.last().unwrap();
                o = p.oxygen_at(1.);
                if p.kind == Kind::Bed {
                    beds += 1
                }
            }
            assert_eq!(beds, 1);
            assert_eq!(o, 1. - oxygen);
            assert_eq!(last, a.parts[to].center);
        }
    }
    assert_eq!(used.len() + 10, a.parts.len());
}
#[test]
fn meshes_are_finite_and_indexed() {
    let a = Atlas::build();
    for m in [
        Mesh::heart(&a, true),
        Mesh::heart(&a, false),
        Mesh::reference(&a),
        Mesh::vessels(&a, true),
        Mesh::vessels(&a, false),
        Mesh::realistic_vessels(&a, true),
        Mesh::realistic_vessels(&a, false),
        Mesh::micro(),
        Mesh::cell(true),
        Mesh::cell(false),
    ] {
        assert!(!m.indices.is_empty());
        assert_eq!(m.indices.len() % 3, 0);
        assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()));
        assert!(
            bytemuck::cast_slice::<_, f32>(&m.vertices)
                .iter()
                .all(|x| x.is_finite())
        );
    }
}

#[test]
fn vessel_walls_preserve_flow_centerlines() {
    let a = Atlas::build();
    let mesh = Mesh::realistic_vessels(&a, true);
    let mut rings = mesh
        .vertices
        .chunk_by(|x, y| x.meta[0] == y.meta[0] && x.anchor == y.anchor);
    for (id, part) in a.parts.iter().enumerate().filter(|(_, p)| p.vessel()) {
        for (k, point) in part.points.iter().enumerate() {
            let ring = rings.next().unwrap();
            let v = ring[0];
            assert_eq!(v.meta[0], id as f32);
            assert_eq!(v.meta[1], part.circuit as f32);
            assert_eq!(v.anchor, point.extend(0.).to_array());
            assert_eq!(
                v.normal[3],
                part.oxygen_at(k as f32 / (part.points.len() - 1) as f32)
            );
            assert_eq!(
                v.position[3],
                match part.kind {
                    Kind::Artery => 13.,
                    Kind::Vein => 14.,
                    Kind::Bed => 15.,
                    _ => unreachable!(),
                }
            );
            let last = ring.last().unwrap();
            assert_eq!((v.meta[2], last.meta[2]), (0., 1.));
        }
    }
    assert!(rings.next().is_none());
}

#[test]
fn names_and_sides_are_explicit() {
    let a = Atlas::build();
    assert_eq!(a.unique("Missing vessel"), None);
    for name in [
        "Descending aorta",
        "Azygos vein",
        "Thoracic aorta",
        "Lobar artery",
        "Lobar vein",
    ] {
        assert!(a.named(name).count() > 1);
        assert_eq!(a.unique(name), None);
    }
    for name in [
        "Superior vena cava",
        "Pulmonary trunk",
        "Left superior pulmonary vein",
        "Left pulmonary artery",
        "Abdominal aorta",
    ] {
        assert!(a.unique(name).is_some(), "{name}");
    }
    for name in [
        "Common carotid artery",
        "Femoral artery",
        "Alveolar capillaries",
    ] {
        let right = a.ipsilateral(name, RIGHT_LUNG).unwrap();
        let left = a.ipsilateral(name, LEFT_LUNG).unwrap();
        assert!(a.parts[right].center.x < 0. && a.parts[left].center.x > 0.);
    }
}

#[test]
fn cutaway_keeps_chambers_and_valves_across_shells() {
    let atlas = Atlas::build();
    let shell = Mesh::heart_shell(true);
    let interior = Mesh::heart_interior(&atlas);
    let full = Mesh::heart(&atlas, true);
    let offset = shell.vertices.len();
    assert_eq!(offset + interior.vertices.len(), full.vertices.len());
    assert_eq!(&full.indices[..shell.indices.len()], shell.indices);
    assert!(
        full.indices[shell.indices.len()..]
            .iter()
            .copied()
            .eq(interior.indices.iter().map(|&index| index + offset as u32))
    );
    for id in [RA, RV, LA, LV, TRICUSPID, MITRAL, PULMONIC, AORTIC] {
        let material = if id < 4 { 2. } else { 4. };
        assert!(
            interior
                .vertices
                .iter()
                .any(|v| v.meta[0] == id as f32 && v.position[3] == material)
        );
    }
}
