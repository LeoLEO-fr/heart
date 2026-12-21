"""Build a continuous section and a mask for the closed heart from the two bundled CC0 Grab3D hearts.

Run: blender --background --threads 4 --python tools/build_heart_interior.py
No downloads or third-party Python packages are needed (Blender supplies NumPy).
The result is a visual teaching mesh, NOT a sealed CFD domain.
"""
from pathlib import Path
import hashlib
import json
import struct

import bpy
import numpy as np
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "app/assets"
# Centers in source atlas cm, ordered as in exterior.rs. Chamber targets are
# suspended above the endocardium. Valve targets lie on the exposed cusps.
LANDMARKS = np.array([
    [-2.25, 1.15, 2.08], [-1.4, -2.85, 2.56],
    [2.91, 1.55, 2.03], [2.75, -2.5, 2.63],
    [-1.86, -.62, 2.15], [2.96, -.11, 2.41],
    [.82, 1.94, 2.33], [-.46, 3.48, 2.22],
])
FIT_SCALE = np.array([.92, .84, .82])
FIT_OFFSET = np.array([.28, -.59, .08])
CENTER = np.array([.8, -1., .35])
INSET = .18
AO_REACH = 1.3
AO_SAMPLES = 32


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


def register(points):
    """Deepen the relief without folding the septum or splitting thin tissues.

    Across the inclined plane of the cut, stretch the ventricular and atrial
    recesses and compress the deep posterior wall. At fixed x,y the derivative
    in z is always positive (>= .63 before scaling). Fade out at the great
    vessels. No vertex snaps to a ray intersection on a different surface.
    """
    p = points.copy()
    _, y, z = points.T
    t = np.clip((4.8 - y) / 2.2, 0., 1.)
    relief = .63 * z + 1.22 * np.tanh((z - 1.96 + .17 * y) / 1.08) - .22
    p[:, 2] += t * t * (3. - 2. * t) * (relief - z)
    return p * FIT_SCALE + FIT_OFFSET


def smooth_normals(points, faces):
    # glTF splits vertices along UV seams. Share geometric normals on the two
    # sides of a seam so that both the light bake and specular highlights match.
    welded, reverse = np.unique(points.round(6), axis=0, return_inverse=True)
    reverse = reverse.ravel()
    tri = points[faces]
    normals = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
    sums = np.zeros_like(welded)
    for column in faces.T:
        np.add.at(sums, reverse[column], normals)
    sums /= np.maximum(1e-14, np.linalg.norm(sums, axis=1))[:, None]
    return sums[reverse]


def visibility(points, faces, normals):
    """Cosine-weighted short-range visibility. One deterministic bake per LOD."""
    tree = BVHTree.FromPolygons(points.tolist(), faces.tolist(), all_triangles=True)
    indices = np.arange(AO_SAMPLES)
    angle = indices * np.pi * (3. - np.sqrt(5.))
    z = 1. - (2. * indices + 1.) / AO_SAMPLES
    r = np.sqrt(1. - z * z)
    origins = (points + normals * .008).tolist()
    occluded = np.zeros(len(points))
    total = np.zeros(len(points))
    for direction in zip(r * np.cos(angle), r * np.sin(angle), z):
        weights = np.maximum(0., (normals * direction).sum(axis=1))
        total += weights
        for i in np.flatnonzero(weights):
            distance = tree.ray_cast(origins[i], direction, AO_REACH)[3]
            if distance is not None:
                occluded[i] += weights[i] * (1. - distance / AO_REACH)
    return 1. - occluded / np.maximum(total, 1e-8)


def leaflet_mask(obj, faces, uv, points):
    # The source material paints the collagenous leaflets and chordae pale.
    # Sample its linear base color, then constrain the mask to the four valves
    # so pale fat and the cut edges of the myocardium stay still.
    image = next(n.image for n in obj.active_material.node_tree.nodes
                 if n.type == 'TEX_IMAGE' and n.image.colorspace_settings.name == 'sRGB')
    pixels = np.empty(image.size[0] * image.size[1] * 4, dtype=np.float32)
    image.pixels.foreach_get(pixels)
    xy = ((uv % 1.) * image.size[:]).astype(np.int32)
    rgb = np.zeros_like(points)
    rgb[faces.ravel()] = pixels.reshape(-1, 4)[xy[:, 0] + image.size[0] * xy[:, 1], :3]
    pale = np.clip((rgb[:, 1] - .38 * rgb[:, 0]) * 4., 0., 1.)
    weight = np.zeros(len(points))
    for i, valve in enumerate(LANDMARKS[4:]):
        axes = [1.95, 1.75, 1.35] if i < 2 else [.88, .97, .92]
        d = np.linalg.norm((points - valve) / axes, axis=1)
        weight = np.maximum(weight, np.clip((1. - d) * 3., 0., 1.))
    return pale * weight


def inside_shell(tree, points):
    # Only the near view behind the opaque exterior uses this mask. Keep
    # complete triangles with clearance, excluding the posterior duplicate
    # wall and distal great vessels. The study view always uses every face.
    inside = np.zeros(len(points), dtype=bool)
    for i in np.flatnonzero((points[:, 1] < 2.8) & (points[:, 2] > -1.65)):
        delta = points[i] - CENTER
        boundary = tree.ray_cast(CENTER, delta, 30.)[3]
        inside[i] = boundary is not None and np.linalg.norm(delta) + INSET < boundary
    return inside


def glb(asset):
    """Read the JSON and BIN chunks of one of the source GLBs."""
    data = (ASSETS / asset).read_bytes()
    length, kind = struct.unpack_from("<I4s", data, 12)
    header = json.loads(data[20:20+length])
    size, binary = struct.unpack_from("<I4s", data, 20+length)
    if kind != b"JSON" or binary != b"BIN\0" or size + length + 28 != len(data):
        raise ValueError(f"Unexpected GLB chunks in {asset}")
    return header, data[28+length:]


def weld_valve_weights(doc, payload):
    """Match the exact float32 positions the GPU receives, including UV splits."""
    attributes = doc["meshes"][0]["primitives"][0]["attributes"]

    def channel(name, component, dtype, width):
        accessor = doc["accessors"][attributes[name]]
        view = doc["bufferViews"][accessor["bufferView"]]
        assert accessor["componentType"] == component and accessor["type"] == f"VEC{width}"
        size = np.dtype(dtype).itemsize
        offset = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
        return np.ndarray((accessor["count"], width), dtype=dtype, buffer=payload,
                          offset=offset, strides=(view.get("byteStride", size * width), size))

    positions = channel("POSITION", 5126, "<f4", 3)
    weights = channel("COLOR_0", 5123, "<u2", 4)[:, 1]
    _, welded, count = np.unique(positions, axis=0, return_inverse=True, return_counts=True)
    welded = welded.ravel()
    average = np.bincount(welded, weights=weights) / count
    weights[:] = np.rint(average[welded])


def finalize(name):
    """Keep the original JPEG maps in High without shipping a second mesh."""
    doc, mesh = glb(name)
    payload = bytearray(mesh)
    if name == "interior.glb" and "materials" not in doc:
        source, data = glb("cutaway.glb")
        for key in ("materials", "samplers", "textures", "images"):
            doc[key] = source[key]
        doc["meshes"][0]["primitives"][0]["material"] = 0
        for image in doc["images"]:
            view = source["bufferViews"][image["bufferView"]]
            start, length = view.get("byteOffset", 0), view["byteLength"]
            image["bufferView"] = len(doc["bufferViews"])
            doc["bufferViews"].append({"buffer": 0, "byteOffset": len(payload), "byteLength": length})
            payload.extend(data[start:start+length])
            payload.extend(bytes(-len(payload) % 4))
    weld_valve_weights(doc, payload)
    doc["buffers"][0]["byteLength"] = len(payload)
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    with (ASSETS / name).open("wb") as file:
        file.write(struct.pack("<4sIII4s", b"glTF", 2, 28 + len(header) + len(payload),
                               len(header), b"JSON"))
        file.write(header)
        file.write(struct.pack("<I4s", len(payload), b"BIN\0"))
        file.write(payload)


def main():
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    exterior = load("human-heart.glb")
    shell, shell_faces = arrays(exterior, 115., np.array([.8, -7., .35]))
    tree = BVHTree.FromPolygons(shell.tolist(), shell_faces.tolist(), all_triangles=True)
    cutaway = load("cutaway.glb")
    source, faces = arrays(cutaway, 125., np.array([.6, -7.5, 0.]))
    points = register(source)
    source_uv = np.empty(len(cutaway.data.loops) * 2, dtype=np.float32)
    cutaway.data.uv_layers.active.data.foreach_get("uv", source_uv)
    valves = leaflet_mask(cutaway, faces, source_uv.reshape(-1, 2), source)
    mesh = bpy.data.meshes.new("Grab3D continuous cardiac section")
    blender_points = points[:, [0, 2, 1]] * [1, -1, 1]
    mesh.from_pydata(blender_points.tolist(), [], faces.tolist())
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", source_uv)
    for p in mesh.polygons:
        p.use_smooth = True
    mask = mesh.color_attributes.new(name="Tissue", type="FLOAT_COLOR", domain="POINT")
    obj = bpy.data.objects.new("heart-interior", mesh)
    bpy.context.collection.objects.link(obj)
    obj["license"] = "CC0-1.0"
    obj["source"] = "Grab3D human-heart-cutaway.glb; registered to human-heart.glb"
    obj["units"] = "atlas cm"
    obj["fluid_domain"] = False
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    report = {
        "sources": {name: hashlib.sha256((ASSETS / name).read_bytes()).hexdigest()
                    for name in ["human-heart.glb", "cutaway.glb"]},
        "triangles": {}, "closed_triangles": {},
        "source_cutaway_triangles": len(faces), "inset_cm": INSET,
        "fit_scale": FIT_SCALE.tolist(), "fit_offset_cm": FIT_OFFSET.tolist(),
        "landmarks_cm": register(LANDMARKS).round(5).tolist(),
        "occlusion_reach_cm": AO_REACH, "sphere_samples": AO_SAMPLES,
        "fluid_domain": False,
    }
    for key, name in [("interior", "interior.glb"), ("medium", "interior-medium.glb")]:
        if key == "medium":
            mod = obj.modifiers.new("Medium interior LOD", "DECIMATE")
            mod.ratio = .14
            bpy.ops.object.modifier_apply(modifier=mod.name)
            mesh = obj.data
            points, faces = arrays(obj, 1., np.zeros(3))
            mask = mesh.color_attributes["Tissue"]
            colors = np.empty(len(points) * 4, dtype=np.float32)
            mask.data.foreach_get("color", colors)
            valves = colors.reshape(-1, 4)[:, 1]
        print("Baking", key, len(faces), "triangles", flush=True)
        normals = smooth_normals(points, faces)
        ambient = visibility(points, faces, normals)
        fitted = inside_shell(tree, points)
        rgba = np.column_stack([ambient, valves, fitted, np.ones(len(points))])
        mask.data.foreach_set("color", rgba.astype(np.float32).ravel())
        mesh.normals_split_custom_set_from_vertices((normals[:, [0, 2, 1]] * [1, -1, 1]).tolist())
        report["triangles"][key] = len(faces)
        report["closed_triangles"][key] = int(fitted[faces].all(axis=1).sum())
        bpy.ops.export_scene.gltf(filepath=str(ASSETS / name), use_selection=True,
            export_format="GLB", export_materials="NONE", export_extras=True,
            export_vertex_color="ACTIVE", export_active_vertex_color_when_no_material=True)
        finalize(name)
    (ASSETS / "interior.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
