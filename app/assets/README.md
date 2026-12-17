# Heart exterior

[Human Heart by Grab3D](https://grab3d.com/models/anatomy/human-heart/) is supplied under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), as recorded in the source model's node metadata.

* [human-heart.glb](https://grab3d.com/dl/human-heart/human-heart.glb) is the unmodified high-detail download. It contains 800,000 triangles, 425,440 vertices, UVs and three embedded JPEG maps. SHA-256 is `8ef01812200a1a388c12cdd79ac0c052cd86f9dfcc941f89c1124a48ebf9c45c`.
* overview.glb is a CC0 derivative for distant views. To regenerate it in Blender, import human-heart.glb, apply a Decimate modifier in Collapse mode with ratio 0.07, and export GLB with normals and UVs, excluding materials. High uses the original textures at both distances.
* Medium uses overview.glb and three CC0 texture derivatives. Extract the GLB's base color, normal and metallic-roughness JPEGs, then resize each to 1024 × 1024 with ImageMagick using `-resize 1024x1024 -sampling-factor 4:4:4 -quality 92`. Save as color.jpg, normal.jpg and surface.jpg respectively.

# Heart section

[Human Heart Cutaway by Grab3D](https://grab3d.com/models/anatomy/human-heart-cutaway/) is a separate CC0 1.0 asset with modeled chambers, valves and great vessels. The original [download](https://grab3d.com/dl/human-heart-cutaway/human-heart-cutaway.glb) is embedded as `cutaway.glb`. Its node metadata lists 800,000 triangles. The index buffer contains 799,999 triangles and the mesh has 459,097 vertices. SHA-256 is `1e7a92b68eab6e303a8bd39103b0812b31bf24fd3a16fd91664a1abaeb0ca2d5`.

The Medium derivative `cutaway-medium.glb` contains 55,999 triangles. Use the same Blender and texture reduction steps as above with the cutaway source and filenames `cut-color.jpg`, `cut-normal.jpg` and `cut-surface.jpg`. Low uses the procedural teaching model from the anatomy crate.

# Combined heart

The complete Grab3D `human-heart.glb` remains the exterior, with all 800,000
triangles. `interior.glb` is a CC0 derivative of the bundled 799,999-triangle
`cutaway.glb`: 285,685 triangles retain inward-facing tissue and the chamber
cores/valve regions, including both sides of thin leaflets and chordae. The
cutaway's outer wall and great-vessel extensions are excluded. Its original
UVs are retained; use the cutaway's color, normal and surface maps with this
mesh, not the exterior's maps.

The independently authored hearts do not share identical geometry. A manual
axis fit registers the internal tissue to the exterior in atlas centimeters;
vertices beyond a radial shell boundary are projected 0.25 cm inside it. This
is approximate teaching geometry. It is not a watertight chamber mesh, does
not establish valve sealing or chamber connectivity, and must not be used as a
CFD domain without further reconstruction. The original source GLBs are
unchanged.

`interior-medium.glb` is a 45,709-triangle derivative for Medium quality.
Low retains the procedural teaching heart. Regenerate both derivatives with
Blender 4.3.2 (NumPy ships with Blender):

```sh
blender --background --threads 4 --python tools/build_heart_interior.py
```

The output meshes are already in atlas centimeters, Y up. Do not apply either
source GLB's scale/offset a second time. `interior.json` records source SHA-256
hashes, the fit, transformed chamber/valve landmarks, triangle counts and
projection statistics. The Blender workflow preserves UV coordinates but
omits materials/textures to avoid embedding a second copy of the maps.

With a Vulkan driver installed, capture the closed heart, High/Medium sections,
a chamber interior and ventricular contraction using the app's actual wgpu
renderer:

```sh
PULSE_COMPOSITE=1 cargo test --locked -p pulse-atlas capture::capture -- --ignored --nocapture
```

This capture mode enters section views directly for verification; it does not
add a section control to the home navigation. Images are written to
`target/composite-*.png` in the repository.
