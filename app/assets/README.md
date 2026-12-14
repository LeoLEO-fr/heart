# Heart exterior

[Human Heart by Grab3D](https://grab3d.com/models/anatomy/human-heart/) is supplied under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), as recorded in the source model's node metadata.

* [human-heart.glb](https://grab3d.com/dl/human-heart/human-heart.glb) is the unmodified high-detail download. It contains 800,000 triangles, 425,440 vertices, UVs and three embedded JPEG maps. SHA-256 is `8ef01812200a1a388c12cdd79ac0c052cd86f9dfcc941f89c1124a48ebf9c45c`.
* overview.glb is a CC0 derivative for distant views. To regenerate it in Blender, import human-heart.glb, apply a Decimate modifier in Collapse mode with ratio 0.07, and export GLB with normals and UVs, excluding materials. Both meshes share the full model's textures at runtime.

The GLB represents the exterior only. The cutaway and the graph used for tracer motion are defined in the anatomy crate.
