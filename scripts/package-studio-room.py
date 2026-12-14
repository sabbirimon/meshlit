"""Build the Studio Room preview from the pinned public Studio VSIX and native host."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import zipfile

root = Path(__file__).resolve().parents[1]
room = root / "companions/studio-room"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("studio", type=Path, help="Public Meshlit-Studio.vsix from v2.0.51-studio.1")
parser.add_argument("output", type=Path)
args = parser.parse_args()
with args.studio.open("rb") as source:
    if hashlib.file_digest(source, "sha256").hexdigest() != "54b2a0b8b810646305f8c77c6ab44de2e48f2840b3d611189fc2103f7b56bb00":
        parser.error("Download the specified public Studio version")
with tempfile.TemporaryDirectory() as tmp, zipfile.ZipFile(args.studio) as old:
    folder = Path(tmp)
    for name in ("operations.cjs", "studio.cjs"):
        (folder/name).write_bytes(old.read("extension/"+name))
    subprocess.run(["git", "apply", "--directory=.", "--unsafe-paths", str(room/"workbench.patch")], cwd=folder, check=True)
    manifest = json.loads(old.read("extension/package.json"))
    manifest["version"] = "2.0.53"
    extra = json.loads((room/"package.json").read_text())["contributes"]
    for section in ("commands", "viewsWelcome"):
        manifest["contributes"].setdefault(section, []).extend(extra[section])
    manifest["contributes"].setdefault("menus", {}).setdefault("explorer/context", []).append({
        "command": "meshlit.artex.review", "when": "resourceScheme == file && resourceExtname == .json", "group": "navigation@80"
    })
    manifest["contributes"]["views"].setdefault("explorer", []).extend(extra["views"]["explorer"])
    updates = {"extension/package.json": json.dumps(manifest,indent=2).encode(),
               "extension.vsixmanifest":old.read("extension.vsixmanifest").replace(b'Version="2.0.51"',b'Version="2.0.53"')}
    for name in ("operations.cjs","studio.cjs"):
        updates["extension/"+name]=(folder/name).read_bytes()
    with zipfile.ZipFile(args.output,"x",zipfile.ZIP_DEFLATED) as output:
        for item in old.infolist():
            output.writestr(item,updates.get(item.filename,old.read(item)))
        output.write(room/"extension.cjs","extension/companion-room.cjs")
        output.write(room/"artex-review.cjs","extension/artex-review.cjs")
        output.write(room/"panel.html","extension/panel.html")
        output.write(room/"README.md","extension/COMPANIONS.md")
        output.write(root/"crates/meshlit-desktop/target/release/studio-room","extension/studio-room")
        for asset in sorted((root/"crates/meshlit-desktop/assets").iterdir()):
            output.write(asset,"extension/assets/"+asset.name)
