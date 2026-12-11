#!/usr/bin/env python3
"""Check owned source-port provenance. Does not qualify a device or download code.

The JVM layer is gone. The port that used to be checked as Kotlin now
lives in the C ABI under ``core-hyperl/src/main/cpp``, so the manifest
tracks those files and this script checks their hashes.
"""
import argparse
import hashlib
import json
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--upstream', type=Path)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
manifest = json.loads((root / 'docs/hyperl/PORT_PROVENANCE.json').read_text())
assert manifest['format'] == 'hyperl-port-provenance/2'

for entry in manifest['files']:
    path = root / entry['file']
    assert path.is_file(), f'Missing ported file: {entry["file"]}'
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    assert digest == entry['normalizedSha256'], f'Port changed: {entry["file"]}'
    if args.upstream:
        original = (args.upstream / 'native' / Path(entry['file']).name).read_bytes()
        assert hashlib.sha256(original).hexdigest() == digest, f'Upstream mismatch: {entry["file"]}'

print(
    f"HyperL port provenance matches {len(manifest['files'])} portable files; "
    "no hardware claim"
)
