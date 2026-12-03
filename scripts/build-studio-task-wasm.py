"""Rebuild the fixed Studio guest with the packaged Zig compiler. No network or SDK needed."""
import argparse
import base64
import hashlib
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--zig", default="zig")
parser.add_argument("--check", action="store_true", help="Verify the checked-in payload without modifying it")
args = parser.parse_args()
source = root / "companions/native-studio/task-sandbox/tasks.c"
dest = root / "companions/native-studio/extension/task-sandbox-payload.cjs"
with tempfile.TemporaryDirectory() as work:
    artifact = Path(work) / "tasks.wasm"
    subprocess.run([args.zig, "cc", "-target", "wasm32-freestanding", "-std=c11", "-Oz", "-nostdlib",
                    "-fno-builtin", "-Wl,--no-entry", "-Wl,--export-memory", "-Wl,--strip-all",
                    "-Wl,-z,stack-size=16384", "-Wl,--initial-memory=327680", "-Wl,--max-memory=327680",
                    str(source), "-o", str(artifact)], check=True)
    binary = artifact.read_bytes()
    code = ("// Generated from tasks.c by scripts/build-studio-task-wasm.py\n"
            "// Guest SHA-256 " + hashlib.sha256(binary).hexdigest() + "\n"
            "(function (root) {\n  'use strict';\n  const packed = '" + base64.b64encode(binary).decode() +
            "';\n  if (typeof module === 'object' && module.exports) module.exports = packed;\n"
            "  else root.MeshlitTaskPayload = packed;\n})(globalThis);\n")
    if args.check:
        if dest.read_text() != code:
            raise SystemExit("Guest differs from the checked-in payload")
    else:
        dest.write_text(code)
    print(f"{len(binary)} bytes, SHA-256 {hashlib.sha256(binary).hexdigest()}")
