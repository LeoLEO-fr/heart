# Heart exterior

[Human Heart by Grab3D](https://grab3d.com/models/anatomy/human-heart/) is supplied under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), as recorded in the source model's node metadata.

* [human-heart.glb](https://grab3d.com/dl/human-heart/human-heart.glb) is the unmodified high-detail download. It contains 800,000 triangles, 425,440 vertices, UVs and three embedded JPEG maps. SHA-256 is `8ef01812200a1a388c12cdd79ac0c052cd86f9dfcc941f89c1124a48ebf9c45c`.
* overview.glb is a CC0 derivative for distant views. To regenerate it in Blender, import human-heart.glb, apply a Decimate modifier in Collapse mode with ratio 0.07, and export GLB with normals and UVs, excluding materials. High uses the original textures at both distances.
* Medium uses overview.glb and three CC0 texture derivatives. Extract the GLB's base color, normal and metallic-roughness JPEGs, then resize each to 1024 × 1024 with ImageMagick using `-resize 1024x1024 -sampling-factor 4:4:4 -quality 92`. Save as color.jpg, normal.jpg and surface.jpg respectively.

# Heart section

[Human Heart Cutaway by Grab3D](https://grab3d.com/models/anatomy/human-heart-cutaway/) is a separate CC0 1.0 asset with modeled chambers, valves and great vessels. The original [download](https://grab3d.com/dl/human-heart-cutaway/human-heart-cutaway.glb) is preserved as `cutaway.glb`. Its node metadata lists 800,000 triangles. The index buffer contains 799,999 triangles and the mesh has 459,097 vertices. SHA-256 is `1e7a92b68eab6e303a8bd39103b0812b31bf24fd3a16fd91664a1abaeb0ca2d5`.

The original Medium derivative `cutaway-medium.glb` contains 55,999 triangles. Use the same Blender and texture reduction steps as above with the cutaway source and filenames `cut-color.jpg`, `cut-normal.jpg` and `cut-surface.jpg`. Low uses the procedural teaching model from the anatomy crate.

# Combined heart

The intact heart retains the original 800,000-triangle exterior. The High
section uses all 799,999 triangles of the CC0 cutaway, including its own rim,
vessel roots, papillary muscles, trabeculae, valve leaflets and chordae.
The section keeps the source UVs and embeds the three original JPEG maps in
`interior.glb`. Medium uses `interior-medium.glb` with 111,999 triangles and
the smaller JPEGs above. Low keeps the procedural teaching heart.

The models were authored independently. A smooth depth transform deepens the
recesses across the inclined cutting plane and fades toward the great vessels.
It preserves the depth ordering of points at each x,y. Normals are shared at
coincident UV seams. The output is Y up in atlas centimeters. Each mesh stores
three scalar attributes in the linear channels of `COLOR_0`.

* Red encodes ambient visibility. A cosine-weighted ray bake samples the
  outward hemisphere and attenuates nearby occluders over 1.3 cm.
* Green weights valve motion. The source material's pale tissue is masked by
  proximity to the four valve landmarks. This is an approximate visual rig.
* Blue records a clearance test against the intact heart. The loader puts
  faces with all three corners inside the mask first in the index buffer.
  The near view beneath the closed shell draws this prefix (472,509 triangles
  on High and 63,845 on Medium). The dedicated section draws the whole buffer.

The camera can enter or leave the study without reloading the same surfaces.
The mask excludes the distal vessels and part of the posterior wall. It is
a radial test from one interior point and cannot guarantee clearance in every
concavity. The surfaces are educational approximations with open boundaries.
They do not define sealed chambers or a computational fluid dynamics domain.

Regenerate both derivatives with Blender 4.3.2 and its bundled NumPy.

```sh
blender --background --threads 4 --python-exit-code 1 --python tools/build_heart_interior.py
```

`interior.json` records source SHA-256 hashes, placement, transformed chamber
and valve landmarks, bake parameters and triangle counts. Keep the eight
centers in `app/src/exterior.rs` aligned with it. Run the Vulkan capture test
for comparisons of the intact surface, ventricular interior, both levels of
detail, valve close-ups and contraction.

```sh
PULSE_COMPOSITE=1 cargo test --locked -p pulse-atlas capture::capture -- --ignored --nocapture
```

The test writes `target/composite-*.png` at the repository root.
