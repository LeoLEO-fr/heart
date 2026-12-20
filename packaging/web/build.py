"""Build the static WebGL 2 application and its standalone release archive."""
import base64
import hashlib
import json
import os
import struct
import sys
from pathlib import Path
import shutil
import subprocess
import tomllib
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[2]
TRIPLE = "wasm32-unknown-unknown"


def glb(asset):
    """Read the JSON and BIN chunks of one of the source GLBs."""
    data = (ROOT / "app" / "assets" / asset).read_bytes()
    length, kind = struct.unpack_from("<I4s", data, 12)
    header = json.loads(data[20:20+length])
    size, binary = struct.unpack_from("<I4s", data, 20+length)
    if kind != b"JSON" or binary != b"BIN\0" or size + length + 28 != len(data):
        raise ValueError(f"Unexpected GLB chunks in {asset}")
    return header, data[28+length:]


def textured_interior(path):
    """Reuse the three cutaway maps without shipping its second, unused mesh."""
    doc, mesh = glb("interior.glb")
    source, data = glb("cutaway.glb")
    for key in ("materials", "samplers", "textures", "images"):
        doc[key] = source[key]
    doc["meshes"][0]["primitives"][0]["material"] = 0
    payload = bytearray(mesh)
    for image in doc["images"]:
        view = source["bufferViews"][image["bufferView"]]
        start, length = view.get("byteOffset", 0), view["byteLength"]
        image["bufferView"] = len(doc["bufferViews"])
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(payload), "byteLength": length})
        payload.extend(data[start:start+length])
        payload.extend(bytes(-len(payload) % 4))
    doc["buffers"][0]["byteLength"] = len(payload)
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    with path.open("wb") as file:
        file.write(struct.pack("<4sIII4s", b"glTF", 2, 28 + len(header) + len(payload),
                               len(header), b"JSON"))
        file.write(header)
        file.write(struct.pack("<I4s", len(payload), b"BIN\0"))
        file.write(payload)


def integrity(path):
    with path.open("rb") as file:
        digest = hashlib.file_digest(file, "sha256").digest()
    return "sha256-" + base64.b64encode(digest).decode()


def main():
    os.chdir(ROOT)
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
    site = target / "web"
    with open("Cargo.lock", "rb") as lock:
        version = next(p["version"] for p in tomllib.load(lock)["package"]
                       if p["name"] == "wasm-bindgen")
    install = f"cargo install --locked wasm-bindgen-cli --version {version}"
    if not shutil.which("wasm-bindgen") or subprocess.check_output(
        ["wasm-bindgen", "--version"], text=True
    ).split()[1] != version:
        raise SystemExit(f"Install the CLI matching Cargo.lock with {install}")

    site.mkdir(parents=True, exist_ok=True)
    shutil.copyfile("app/assets/human-heart.glb", site / "human-heart.glb")
    textured_interior(site / "interior.glb")
    # Keep target_features for wasm-bindgen. Native release profiles are unchanged.
    env = dict(os.environ, CARGO_PROFILE_RELEASE_STRIP="debuginfo",
               PULSE_HEART_SRI=integrity(site / "human-heart.glb"),
               PULSE_INTERIOR_SRI=integrity(site / "interior.glb"))
    subprocess.run(["cargo", "build", "--release", "--locked", "--target", TRIPLE,
                    "-p", "pulse-atlas", "--lib"], check=True, env=env)
    subprocess.run(["wasm-bindgen", "--target", "web", "--no-typescript",
                    "--out-dir", site, target / TRIPLE / "release" / "pulse_atlas.wasm"],
                   check=True)
    files = ["index.html", "boot.js", "pulse.svg"]
    for name in files:
        shutil.copyfile(ROOT / "packaging" / "web" / name, site / name)
    shutil.copyfile("LICENSE", site / "LICENSE")
    with (site / "THIRD-PARTY.txt").open("wb") as notices:
        subprocess.run([sys.executable, "packaging/notices.py", TRIPLE], stdout=notices, check=True)
    files += ["human-heart.glb", "interior.glb", "pulse_atlas.js", "pulse_atlas_bg.wasm",
              "LICENSE", "THIRD-PARTY.txt"]
    archive_path = target / "Pulse-Atlas-web.zip"
    with ZipFile(archive_path, "w", ZIP_DEFLATED) as archive:
        for name in files:
            archive.write(site / name, name)
    print(f"Static files in {site}\nRelease archive at {archive_path}")


if __name__ == "__main__":
    main()
