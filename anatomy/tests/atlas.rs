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
