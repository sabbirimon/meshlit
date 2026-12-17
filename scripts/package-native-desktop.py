"""Build a portable MeshLit desktop and test real inference after extraction."""
from pathlib import Path
import hashlib
import json
import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
STUDIO = {
    "Windows-X64": "762645fc10c144de1e9cf90dbc248a756533e1a66428783e0f0bcca33bff45a3",
    "Linux-X64": "44e2aecc40118a99697c070d547f409b29ca274f157205a4d574e85e0072f572",
    "macOS-ARM64": "876fc99d2e0702744746e341cbbb64f027f4e1d354786ea528ea1fb1bfb0c374",
    "macOS-Intel": "1bb40dfbe5678a8c46e4b80db2b9e936993277524ee900e243a2b2f4bc35f671",
}

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def package(target, runtime, out):
    if digest(runtime) != STUDIO[target]:
        raise ValueError("Unexpected runtime archive")
    extension = ".exe" if os.name == "nt" else ""
    mac = sys.platform == "darwin"
    launcher = "MeshLit" + extension
    worker = "llama-server" + extension
    models = ROOT / "app/src/main/assets/models"
    manifest = json.loads((models / "bundled-model.json").read_bytes())
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        app = root / ("MeshLit.app" if mac else "MeshLit")
        binaries = app / "Contents/MacOS" if mac else app
        resources = app / "Contents/Resources" if mac else app
        binaries.mkdir(parents=True)
        notices = resources / "licenses"
        notices.mkdir(parents=True)
        with zipfile.ZipFile(runtime) as archive:
            for name in (worker, manifest["filename"], "Qwen-LICENSE", "llama.cpp-LICENSE"):
                archive.extract(name, notices if "LICENSE" in name else resources)
            info = json.loads(archive.read("local-runtime.json"))
        if digest(resources / worker) != info["server_sha256"] or digest(resources / manifest["filename"]) != manifest["sha256"]:
            raise ValueError("Bundled model or server mismatch")
        (resources / worker).chmod(0o755)
        subprocess.run([resources / worker, "--version"], check=True, timeout=30)
        shutil.copy2(ROOT / "crates/meshlit-desktop/target/release" / ("meshlit-desktop" + extension), binaries / launcher)
        for name in ("LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md", "core-hyperl/LICENSE"):
            shutil.copy2(ROOT / name, notices / ("HyperL-LICENSE" if "/" in name else name))
        for name in ("NOTICE", "LICENSE_HISTORY.md", "Apache-2.0.txt", "REVISION"):
            shutil.copy2(ROOT / "core-hyperl" / name, notices / ("HyperL-" + name))
        shutil.copy2(models / "bundled-model.json", resources)
        shutil.copy2(models / "THIRD_PARTY_NOTICES.txt", notices)
        shutil.copy2(ROOT / "docs/DESKTOP_RELEASE.md", resources / "START.md")
        live = os.getenv("MESHLIT_LIVE_RUNTIME")
        if live:
            from embed_live import embed
            embed(app, Path(live))
        if mac:
            shutil.copy2(ROOT / "desktopApp/distribution/icons/meshlit.icns", resources)
            with (app / "Contents/Info.plist").open("wb") as stream:
                plistlib.dump(dict(CFBundleIdentifier="bd.com.imon.meshlit.nativechat", CFBundleExecutable=launcher,
                    CFBundleName="MeshLit", CFBundleIconFile="meshlit.icns", CFBundlePackageType="APPL",
                    CFBundleVersion="2", CFBundleShortVersionString="0.2.0", NSHighResolutionCapable=True), stream)
            for path in (resources / worker, app):
                subprocess.run(["codesign", "--force", "--sign", "-", path], check=True)
            subprocess.run(["codesign", "--verify", "--strict", "--deep", app], check=True)
        dest = out / f"MeshLit-Desktop-{target}.zip"
        extracted = root / "fresh install"
        if live and mac:
            # Electron frameworks require symlinks, permissions and the nested signature.
            if dest.exists():
                raise FileExistsError(dest)
            subprocess.run(["ditto", "-c", "-k", "--keepParent", "--norsrc", app, dest], check=True)
            subprocess.run(["ditto", "-x", "-k", dest, extracted], check=True)
            subprocess.run(["codesign","--verify","--strict","--deep",extracted / app.name], check=True)
        else:
            with zipfile.ZipFile(dest, "x", zipfile.ZIP_DEFLATED, compresslevel=1) as bundle:
                for item in sorted(app.rglob("*")):
                    if item.is_file():
                        bundle.write(item, item.relative_to(root))
            with zipfile.ZipFile(dest) as bundle:
                bundle.extractall(extracted)
        for path in (binaries / launcher, resources / worker):
            (extracted / path.relative_to(root)).chmod(0o755)
        subprocess.run([extracted / (binaries / launcher).relative_to(root), "--local-check"], check=True, timeout=240)


if __name__ == "__main__":
    package(sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3]))
