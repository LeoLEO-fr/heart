# Heart exterior

[Human Heart by Grab3D](https://grab3d.com/models/anatomy/human-heart/) is supplied under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), as recorded in the source model's node metadata.

* [human-heart.glb](https://grab3d.com/dl/human-heart/human-heart.glb) is the unmodified high-detail download. It contains 800,000 triangles, 425,440 vertices, UVs and three embedded JPEG maps. SHA-256 is `8ef01812200a1a388c12cdd79ac0c052cd86f9dfcc941f89c1124a48ebf9c45c`.
* overview.glb is a CC0 derivative for distant views. To regenerate it in Blender, import human-heart.glb, apply a Decimate modifier in Collapse mode with ratio 0.07, and export GLB with normals and UVs, excluding materials. High uses the original textures at both distances.
* Medium uses overview.glb and three CC0 texture derivatives. Extract the GLB's base color, normal and metallic-roughness JPEGs, then resize each to 1024 × 1024 with ImageMagick using `-resize 1024x1024 -sampling-factor 4:4:4 -quality 92`. Save as color.jpg, normal.jpg and surface.jpg respectively.

The GLB represents the exterior only. On Medium and High the cutaway clips the same exterior in scene.wgsl. The anatomy crate provides the chamber interiors, valves, Low shell and tracer paths.
