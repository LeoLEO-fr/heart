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
            let serial_beds = route.iter().any(|&id| {
                matches!(
                    a.parts[id].name.as_str(),
                    "Hepatic portal vein" | "Glomerular capillaries"
                )
            });
            assert_eq!(beds, if serial_beds { 2 } else { 1 });
            assert_eq!(
                route.iter().filter(|&&id| a.parts[id].gas_exchange).count(),
                1
            );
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
            assert_eq!(v.anchor, point.extend(part.radius).to_array());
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
        "Abdominal aorta",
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

#[test]
fn one_connected_circulation_with_unique_selectable_names() {
    let a = Atlas::build();
    let mut names = std::collections::HashSet::new();
    for (id, p) in a.parts.iter().enumerate() {
        let label = a.label(id, |s| s);
        assert!(names.insert(label.clone()), "Duplicate label: {label}");
        if p.vessel() {
            assert!(!a.links[id].upstream.is_empty(), "{label}");
            assert!(!a.links[id].downstream.is_empty(), "{label}");
        }
    }
    // Reachable both from and back to LV implies strong connectivity.
    for reverse in [false, true] {
        let mut seen = vec![false; a.parts.len()];
        let mut queue = vec![LV];
        while let Some(id) = queue.pop() {
            if std::mem::replace(&mut seen[id], true) {
                continue;
            }
            let link = &a.links[id];
            queue.extend(if reverse {
                &link.upstream
            } else {
                &link.downstream
            });
        }
        for (i, p) in a.parts.iter().enumerate() {
            assert_eq!(seen[i], p.vessel() || i < 8, "{}", a.label(i, |s| s));
        }
    }
    assert_eq!(a.links[LV].downstream, [AORTIC]);
    assert_eq!(a.links[RA].downstream, [TRICUSPID]);
    assert_eq!(a.links[RV].downstream, [PULMONIC]);
    assert_eq!(a.links[LA].downstream, [MITRAL]);
}

#[test]
fn portal_and_regional_drainage() {
    let a = Atlas::build();
    for chain in [
        &[
            "Jejunal veins",
            "Superior mesenteric vein",
            "Hepatic portal vein",
            "Hepatic sinusoids",
            "Hepatic vein",
        ][..],
        &[
            "Left colic vein",
            "Inferior mesenteric vein",
            "Splenic vein",
            "Hepatic portal vein",
        ],
        &[
            "Aortic root",
            "Left coronary artery",
            "Anterior interventricular artery",
        ],
        &[
            "Vertebral artery",
            "Basilar artery",
            "Posterior cerebral artery",
        ],
        &[
            "External iliac artery",
            "Femoral artery",
            "Femoral artery",
            "Popliteal artery",
        ],
        &[
            "Dorsal digital vein of foot",
            "Dorsal metatarsal vein",
            "Dorsal venous arch of foot",
        ],
        &[
            "Palmar digital vein",
            "Deep palmar venous arch",
            "Radial vein",
        ],
    ] {
        assert!(
            a.systemic
                .iter()
                .any(|route| route.windows(chain.len()).any(|ids| {
                    ids.iter()
                        .map(|&id| a.parts[id].name.as_str())
                        .eq(chain.iter().copied())
                })),
            "Missing pathway {chain:?}"
        );
    }
    assert_eq!(
        a.links[a.unique("Basilar artery").unwrap()].upstream.len(),
        2
    );
}

#[test]
fn serial_beds_and_collaterals_use_shared_connections() {
    let a = Atlas::build();
    for id in a.named("Glomerular capillaries") {
        assert_eq!(a.parts[a.links[id].upstream[0]].name, "Afferent arteriole");
        assert_eq!(
            a.parts[a.links[id].downstream[0]].name,
            "Efferent arteriole"
        );
        assert_eq!(a.parts[id].oxygen_at(1.), 1.);
    }
    assert_eq!(a.named("Glomerular capillaries").count(), 10);
    for (name, n) in [
        ("Anterior communicating artery", 1),
        ("Posterior communicating artery", 2),
    ] {
        assert_eq!(a.named(name).count(), n);
        for id in a.named(name) {
            let distal = a.links[id].downstream[0];
            assert_eq!(a.links[distal].upstream.len(), 2);
        }
    }
    assert_eq!(a.named("Intercostal artery").count(), 22);
    assert_eq!(a.named("Segmental pulmonary artery").count(), 20);
}
