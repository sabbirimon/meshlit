"""Assemble a signed development APK from native libraries, workers and the pinned GGUF."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
MODELS = ROOT / "app/src/main/assets/models"
TARGETS = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--abi", choices=TARGETS, action="append")
    parser.add_argument("--debug-keystore", default=Path.home()/".android/debug.keystore", type=Path)
    args = parser.parse_args()
    tools = args.sdk / "build-tools/37.0.0"
    manifest = json.loads((MODELS/"bundled-model.json").read_bytes())
    model = MODELS / manifest["filename"]
    with model.open("rb") as src:
        if hashlib.file_digest(src, "sha256").hexdigest() != manifest["sha256"]:
            parser.error("starter model checksum does not match the pinned release")
    host = {"Darwin":"darwin-x86_64","Linux":"linux-x86_64","Windows":"windows-x86_64"}[platform.system()]
    ndk = Path(os.environ.get("ANDROID_NDK_HOME", args.sdk/"ndk/28.2.13676358"))
    strip = ndk/f"toolchains/llvm/prebuilt/{host}/bin/llvm-strip"
    output = args.output.resolve()
    if output.exists():
        parser.error("choose a new output file")
    output.parent.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        work = Path(temp)
        apk = work / "package.apk"
        subprocess.run([tools/"aapt2", "link", "-I", args.sdk/"platforms/android-34/android.jar",
                        "--manifest", ROOT/"crates/meshlit-desktop/android/AndroidManifest.xml", "-o", apk], check=True)
        with zipfile.ZipFile(apk, "a") as archive:
            for abi in dict.fromkeys(args.abi or TARGETS):
                libs = ROOT/"build/companion-libs"/abi
                binaries = {
                    "libmeshlit_desktop.so": libs/"libmeshlit_desktop.so",
                    "libc++_shared.so": libs/"libc++_shared.so",
                    "libmeshlit_worker.so": ROOT/"crates/meshlit-native/target"/TARGETS[abi]/"release/meshlit-native",
                    "libmeshlit_server.so": ROOT/"build/companion-model"/abi/"bin/llama-server",
                }
                for name, path in binaries.items():
                    stripped = work/name
                    subprocess.run([strip,"--strip-unneeded","-o",stripped,path],check=True)
                    archive.write(stripped, f"lib/{abi}/{name}", compress_type=zipfile.ZIP_DEFLATED)
            archive.write(model, f"assets/{model.name}", compress_type=zipfile.ZIP_STORED)
            for path, name in [(ROOT/"LICENSE","MeshLit-LICENSE"),(ROOT/"NOTICE","NOTICE"),
                               (ROOT/"THIRD_PARTY_NOTICES.md","THIRD_PARTY_NOTICES.md"),
                               (ROOT/"vendored/runanywhere-llama/LICENSE","llama.cpp-LICENSE"),
                               (ROOT/"core-hyperl/LICENSE","HyperL-LICENSE"),
                               (MODELS/"LICENSE-Apache-2.0.txt","model-LICENSE"),
                               (MODELS/"THIRD_PARTY_NOTICES.txt","model-NOTICES"),
                               (MODELS/"bundled-model.json","bundled-model.json")]:
                archive.write(path, f"assets/licenses/{name}")
        aligned, signed = work/"aligned.apk", work/"signed.apk"
        subprocess.run([tools/"zipalign","-P","16","4",apk,aligned],check=True)
        subprocess.run([tools/"apksigner","sign","--ks",args.debug_keystore,
                        "--ks-pass","pass:android","--ks-key-alias","androiddebugkey",
                        "--v4-signing-enabled","false","--out",signed,aligned],check=True)
        subprocess.run([tools/"apksigner","verify","--verbose",signed],check=True)
        subprocess.run([tools/"zipalign","-c","-P","16","4",signed],check=True)
        os.link(signed,output)

if __name__ == "__main__":
    main()
