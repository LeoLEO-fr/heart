"""Extract a fitted interior from the two bundled CC0 Grab3D hearts.

Run: blender --background --threads 4 --python tools/build_heart_interior.py
No downloads or third-party Python packages are needed (Blender supplies NumPy).
The result is a visual teaching mesh, NOT a sealed CFD domain.
"""
from pathlib import Path
import hashlib
import json

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "app/assets"
# Reference coordinates used by the original cutaway in exterior.rs, in cm.
LANDMARKS = np.array([
    [-2.25, 1.45, 1.35], [-1.65, -2.9, 2.25],
    [2.65, 1.45, 1.45], [2.1, -2.9, 2.4],
    [-2.15, -.5, 1.98], [2.32, -.05, 2.48],
    [.85, 1.94, 2.08], [-.51, 3.55, 1.82],
])
FIT_SCALE = np.array([1., .84, .72])
FIT_OFFSET = np.array([.2, -.5, .35])
CENTER = np.array([.8, -1., .35])
INSET = .25


def load(name):
    bpy.ops.import_scene.gltf(filepath=str(ASSETS / name))
    return next(o for o in bpy.context.selected_objects if o.type == "MESH")


def arrays(obj, scale, offset):
    mesh = obj.data
    positions = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", positions)
    positions = positions.reshape(-1, 3)
    # Blender Z up -> glTF Y up, then to the app's cm coordinates.
    positions = positions[:, [0, 2, 1]] * [1, 1, -1] * scale + offset
    faces = np.empty(len(mesh.polygons) * 3, dtype=np.int32)
    assert all(len(p.vertices) == 3 for p in mesh.polygons)
    mesh.loops.foreach_get("vertex_index", faces)
    return positions, faces.reshape(-1, 3)


def main():
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    exterior = load("human-heart.glb")
    cutaway = load("cutaway.glb")
    shell, shell_faces = arrays(exterior, 115., np.array([.8, -7., .35]))
    points, faces = arrays(cutaway, 125., np.array([.6, -7.5, 0.]))
    corners = points[faces]
    centroids = corners.mean(axis=1)
    normals = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    normals /= np.maximum(1e-12, np.linalg.norm(normals, axis=1))[:, None]
    distances = ((centroids[:, None, :] - LANDMARKS[None, :4, :]) ** 2).sum(axis=2)
    nearest = np.argmin(distances, axis=1)
    radial = centroids - LANDMARKS[nearest]
    facing = (normals * radial).sum(axis=1) / np.maximum(1e-12, np.linalg.norm(radial, axis=1))
    # Keep inward-facing tissue. Core/valve regions retain both sides of thin
    # chordae and leaflets, rather than dropping the side facing away from a seed.
    axes = np.array([[1.1, 1.25, .65], [1.15, 1.9, .65], [1.1, 1.25, .65], [1.2, 1.9, .65]])
    core = (((centroids[:, None, :] - LANDMARKS[None, :4, :]) / axes[None, :, :]) ** 2).sum(axis=2).min(axis=1) < 1.
    valves = ((centroids[:, None, :] - LANDMARKS[None, 4:, :]) ** 2).sum(axis=2).min(axis=1) < .85 ** 2
    keep = ((facing < -.06) | core | valves) & (centroids[:, 1] < 3.8) & (centroids[:, 1] > -6.7) & (centroids[:, 2] > -.5)
    source_faces = np.flatnonzero(keep)
    used, remapped = np.unique(faces[keep], return_inverse=True)
    fitted = points[used] * FIT_SCALE + FIT_OFFSET
    # Project protruding vertices into the complete exterior. Both source hearts
    # were authored independently; this is approximate registration, not a claim
    # that the cutaway is an exact dissection of the exterior asset.
    tree = BVHTree.FromPolygons(shell.tolist(), shell_faces.tolist(), all_triangles=True)
    corrections = []
    for i, point in enumerate(fitted):
        delta = point - CENTER
        distance = np.linalg.norm(delta)
        if distance < 1e-8:
            continue
        direction = delta / distance
        hit, _, _, boundary = tree.ray_cast(Vector(CENTER), Vector(direction), 30.)
        if hit is None:
            raise RuntimeError(f"No shell boundary along interior ray {i}")
        if distance > boundary - INSET:
            corrections.append(distance - boundary + INSET)
            fitted[i] = CENTER + direction * max(.05, boundary - INSET)
    # Preserve the source's UV coordinates and winding. Geometry is already in
    # atlas cm, so the app must not apply either source GLB transform again.
    source_uv = np.empty(len(cutaway.data.loops) * 2, dtype=np.float32)
    cutaway.data.uv_layers.active.data.foreach_get("uv", source_uv)
    uv = source_uv.reshape(-1, 3, 2)[keep].reshape(-1, 2)
    mesh = bpy.data.meshes.new("Grab3D internal anatomy, registered")
    blender_points = fitted[:, [0, 2, 1]] * [1, -1, 1]
    mesh.from_pydata(blender_points.tolist(), [], remapped.reshape(-1, 3).tolist())
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", uv.ravel())
    for p in mesh.polygons:
        p.use_smooth = True
    obj = bpy.data.objects.new("heart-interior", mesh)
    bpy.context.collection.objects.link(obj)
    obj["license"] = "CC0-1.0"
    obj["source"] = "Grab3D human-heart-cutaway.glb; fitted to human-heart.glb"
    obj["units"] = "atlas cm"
    obj["fluid_domain"] = False
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    def export(name):
        bpy.ops.export_scene.gltf(filepath=str(ASSETS / name), use_selection=True,
            export_format="GLB", export_materials="NONE", export_extras=True)
    export("interior.glb")
    full_triangles = len(mesh.polygons)
    mod = obj.modifiers.new("Medium interior LOD", "DECIMATE")
    mod.ratio = .16
    bpy.ops.object.modifier_apply(modifier=mod.name)
    export("interior-medium.glb")
    report = {
        "sources": {name: hashlib.sha256((ASSETS / name).read_bytes()).hexdigest()
                    for name in ["human-heart.glb", "cutaway.glb"]},
        "triangles": {"interior": full_triangles, "medium": len(obj.data.polygons)},
        "source_cutaway_triangles": len(faces),
        "fitted_vertices": len(used), "inset_cm": INSET,
        "fit_scale": FIT_SCALE.tolist(), "fit_offset_cm": FIT_OFFSET.tolist(),
        "landmarks_cm": (LANDMARKS * FIT_SCALE + FIT_OFFSET).round(5).tolist(),
        "projected_vertices": len(corrections),
        "largest_projection_cm": max(corrections, default=0.),
        "fluid_domain": False,
    }
    (ASSETS / "interior.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
