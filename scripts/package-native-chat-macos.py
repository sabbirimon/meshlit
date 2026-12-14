"""Build a native macOS chat bundle with an explicitly supplied local model server."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", type=Path, required=True)
    parser.add_argument("--server-sha256", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.output.exists():
        parser.error("choose a new output archive")
    models = ROOT / "app/src/main/assets/models"
    manifest = json.loads((models / "bundled-model.json").read_bytes())
    model = models / manifest["filename"]
    if digest(args.server) != args.server_sha256 or digest(model) != manifest["sha256"]:
        raise ValueError("server or starter model digest mismatch")
    for crate in ("meshlit-native", "meshlit-desktop"):
        subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path",
                        ROOT / f"crates/{crate}/Cargo.toml"], check=True)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.output.parent) as temp:
        app = Path(temp) / "MeshLit Native.app"
        contents = app / "Contents"
        binaries = contents / "MacOS"
        resources = contents / "Resources"
        notices = resources / "licenses"
        binaries.mkdir(parents=True)
        notices.mkdir(parents=True)
        for crate in ("meshlit-native", "meshlit-desktop"):
            shutil.copy2(ROOT / f"crates/{crate}/target/release/{crate}", binaries / crate)
        shutil.copy2(args.server, resources / "llama-server")
        shutil.copy2(model, resources / model.name)
        shutil.copy2(models / "bundled-model.json", resources)
        for source in [ROOT / "LICENSE", ROOT / "NOTICE", ROOT / "THIRD_PARTY_NOTICES.md",
                       models / "LICENSE-Apache-2.0.txt", models / "THIRD_PARTY_NOTICES.txt"]:
            shutil.copy2(source, notices / source.name)
        shutil.copy2(ROOT / "vendored/runanywhere-llama/LICENSE", notices / "llama.cpp-LICENSE")
        shutil.copy2(ROOT / "core-hyperl/LICENSE", notices / "HyperL-LICENSE")
        shutil.copy2(ROOT / "desktopApp/distribution/icons/meshlit.icns", resources)
        with (contents / "Info.plist").open("wb") as f:
            plistlib.dump({"CFBundleIdentifier": "bd.com.imon.meshlit.nativechat",
                           "CFBundleDisplayName": "MeshLit Native", "CFBundleName": "MeshLit Native",
                           "CFBundleExecutable": "meshlit-desktop", "CFBundleIconFile": "meshlit.icns",
                           "CFBundlePackageType": "APPL", "CFBundleVersion": "1",
                           "CFBundleShortVersionString": "0.1.0", "NSHighResolutionCapable": True}, f)
        for item in [resources / "llama-server", binaries / "meshlit-native", app]:
            subprocess.run(["codesign", "--force", "--sign", "-", item], check=True)
        subprocess.run(["codesign", "--verify", "--strict", "--deep", app], check=True)
        archive = Path(temp) / "native-chat.zip"
        subprocess.run(["ditto", "-c", "-k", "--keepParent", app, archive], check=True)
        os.link(archive, args.output)


if __name__ == "__main__":
    main()
