#!/usr/bin/env python3
"""Compile the unmodified HyperL CPU/JNI sources for the desktop adapter.

HyperL retains its separate licence and earlier grants. No sources are relabelled
or modified; output is a relocatable host library, not an Android/GPU backend.
"""
import argparse
import platform
import subprocess
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--jdk-home", required=True, type=Path)
parser.add_argument("--output", required=True, type=Path)
args = parser.parse_args()
host = platform.system()
arch = platform.machine().lower()
if host not in ("Darwin", "Windows") or arch not in ("x86_64", "amd64", "arm64", "aarch64"):
    parser.error("Requires a supported native macOS or Windows host")
if args.output.exists() or not (args.jdk_home / "include/jni.h").is_file():
    parser.error("Requires a new output file and the configured JDK JNI headers")
root = Path(__file__).resolve().parents[1]
source = root / "core-hyperl/src/main/cpp"
args.output.parent.mkdir(parents=True, exist_ok=True)
includes = ["-I" + str(source / "include"), "-I" + str(args.jdk_home / "include"),
            "-I" + str(args.jdk_home / "include" / ("darwin" if host == "Darwin" else "win32"))]
sources = [str(source / "cpu.c"), str(source / "android_jni.c")]
if host == "Darwin":
    subprocess.run(["clang", "-dynamiclib", "-arch", "arm64" if arch in ("arm64", "aarch64") else "x86_64",
        "-mmacosx-version-min=11.0", "-std=c99", "-O2", "-Wall", "-Wextra", "-Werror",
        "-ffp-contract=off", "-fvisibility=hidden"] + includes + sources +
        ["-Wl,-install_name,@rpath/libmeshlit_hyperl.dylib", "-o", str(args.output)], check=True)
else:
    # clang-cl preserves the existing C99 sources and uses the static MSVC runtime.
    subprocess.run(["clang-cl", "/LD", "/MT", "/O2", "/clang:-std=c99", "/clang:-ffp-contract=off"] +
        includes + sources + ["/link", "/OUT:" + str(args.output)], cwd=args.output.parent, check=True)
print("Built native CPU/JNI library; runtime recipe qualification remains separate.")
