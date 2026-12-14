"""Collect asset credits and bundled Rust dependency licenses for one target."""
import json
from pathlib import Path
import subprocess
import sys

# License texts may contain replacement characters (errors="replace"); on
# Windows stdout defaults to cp1252, which cannot encode them.
sys.stdout.reconfigure(encoding="utf-8")

metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1",
    "--filter-platform", sys.argv[1],
]))
print(Path("app/assets/README.md").read_text())
for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
    if package["source"] is None:
        continue
    print("\n", package["name"], package["version"], package["license"],
          package["repository"] or "")
    root = Path(package["manifest_path"]).parent
    files = {p for p in root.iterdir()
             if p.name.lower().startswith(("license", "licence", "copying", "notice"))}
    if package["license_file"]:
        files.add(root / package["license_file"])
    for file in sorted(files):
        if file.is_file():
            print(file.name)
            print(file.read_text(errors="replace"))
