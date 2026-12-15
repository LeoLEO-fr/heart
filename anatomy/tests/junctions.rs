use anatomy::*;
use std::collections::{HashMap, HashSet};

// A path continuity check alone misses a wedge between two oblique open rims.
// Inspect the actual triangles, including their winding (back faces are culled).
#[test]
fn only_heart_ports_have_open_vessel_rims() {
    let a = Atlas::build();
    for build in [Mesh::vessels, Mesh::realistic_vessels] {
        for detail in [false, true] {
            check_rims(&a, build(&a, detail));
        }
    }
}

fn check_rims(a: &Atlas, mesh: Mesh) {
    // At the UV wrap, the duplicate vertex must stay coincident even during
    // animation. Collapse only these copies, never nearby points in space.
    let mut rim = vec![None; mesh.vertices.len()];
    let mut first = 0;
    let mut ports = HashSet::new();
    let mut connected = HashSet::new();
    for (i, v) in mesh.vertices.iter().enumerate() {
        let id = v.meta[0] as Id;
        let p = &a.parts[id];
        let anchor = glam::Vec3::from_slice(&v.anchor);
        let end = anchor == *p.points.last().unwrap();
        if !end && anchor != p.points[0] {
            continue;
        }
        if v.meta[2] == 0. {
            first = i
        }
        let mut index = i;
        if v.meta[2] == 1. {
            let other = &mesh.vertices[first];
            assert_eq!(v.position, other.position);
            assert_eq!(v.anchor, other.anchor);
            assert_eq!(v.normal, other.normal);
            index = first;
        }
        let links = &a.links[id];
        let neighbors = if end {
            &links.downstream
        } else {
            &links.upstream
        };
        if neighbors.iter().any(|&id| a.parts[id].vessel()) {
            rim[i] = Some(index);
            connected.insert((id, end));
        } else {
            ports.insert((id, end));
        }
    }
    assert_eq!(ports.len(), 9);
    assert_eq!(
        ports.len() + connected.len(),
        2 * a.parts.iter().filter(|p| p.vessel()).count()
    );

    let mut edges = HashMap::<(usize, usize), usize>::new();
    for &[u, v, w] in mesh.indices.as_chunks::<3>().0 {
        for (i, j) in [(u, v), (v, w), (w, u)] {
            let (Some(i), Some(j)) = (rim[i as usize], rim[j as usize]) else {
                continue;
            };
            let (x, y) = (&mesh.vertices[i], &mesh.vertices[j]);
            assert_eq!(x.meta[1], y.meta[1], "circuits crossed");
            assert_eq!(x.normal[3], y.normal[3], "oxygen mismatch at junction");
            assert_eq!(x.anchor[..3], y.anchor[..3], "unrelated endpoints joined");
            assert_ne!(i, j);
            *edges.entry((i, j)).or_default() += 1;
        }
    }
    for (&(i, j), &count) in &edges {
        let v = &mesh.vertices[i];
        let id = v.meta[0] as Id;
        let name = || a.label(id, |s| s);
        assert_eq!(count, 1, "overlap on {}", name());
        assert_eq!(
            edges.get(&(j, i)),
            Some(&1),
            "open wall on {} at {:?}",
            name(),
            v.anchor
        );
        if mesh.vertices[j].meta[0] != v.meta[0] {
            let end = glam::Vec3::from_slice(&v.anchor) == *a.parts[id].points.last().unwrap();
            connected.remove(&(id, end));
        }
    }
    assert!(connected.is_empty(), "no wall joining {connected:?}");
}
