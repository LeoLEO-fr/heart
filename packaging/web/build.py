"""Build the static WebGL 2 application and its standalone release archive."""
import os
from pathlib import Path
import shutil
import subprocess
import tomllib
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[2]
TRIPLE = "wasm32-unknown-unknown"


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

    subprocess.run(["cargo", "build", "--release", "--locked", "--target", TRIPLE,
                    "-p", "pulse-atlas", "--lib"], check=True)
    site.mkdir(parents=True, exist_ok=True)
    subprocess.run(["wasm-bindgen", "--target", "web", "--no-typescript",
                    "--out-dir", site, target / TRIPLE / "release" / "pulse_atlas.wasm"],
                   check=True)
    files = ["index.html", "boot.js", "pulse.svg"]
    for name in files:
        shutil.copyfile(ROOT / "packaging" / "web" / name, site / name)
    shutil.copyfile("LICENSE", site / "LICENSE")
    with (site / "THIRD-PARTY.txt").open("wb") as notices:
        subprocess.run(["python3", "packaging/notices.py", TRIPLE], stdout=notices, check=True)
    archive_path = target / "Pulse-Atlas-web.zip"
    with ZipFile(archive_path, "w", ZIP_DEFLATED) as archive:
        for name in files + ["pulse_atlas.js", "pulse_atlas_bg.wasm", "LICENSE", "THIRD-PARTY.txt"]:
            archive.write(site / name, name)
    print(f"Static files in {site}\nRelease archive at {archive_path}")


if __name__ == "__main__":
    main()
