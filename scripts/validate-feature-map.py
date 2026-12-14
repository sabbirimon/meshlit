#!/usr/bin/env python3
"""Validate documentation references; this does not validate runtime behavior.

The JVM layer is gone. The operation inventory now comes from the Rust
host that replaced it, and the module inventory comes from the module
directories that still hold tracked files rather than from Gradle.
"""
import json
import re
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
data = json.loads((root / 'docs/feature-map.json').read_text())

ids = [entry['id'] for entry in data['features']]
assert len(ids) == len(set(ids)), 'Duplicate feature IDs'

for feature in data['features']:
    if feature['id'] in data.get('removedWithTheJvm', []):
        # The implementation went with the JVM layer. The gap is recorded,
        # not silently dropped.
        assert not feature['sources'], f'{feature["id"]}: a removed feature keeps sources'
        continue
    assert feature['sources'], f'{feature["id"]}: no surviving source'
    for source in feature['sources']:
        assert (root / source).is_file(), f'{feature["id"]}: missing {source}'

# The operation inventory is the set the Rust host dispatches on. The agent
# operations went with the deleted core-mcp Kotlin module; they are recorded
# separately rather than silently dropped.
host = (root / 'crates/meshlit-native/src/lib.rs').read_text()
declared = set(re.findall(r'\b[A-Z][A-Z_]{2,}\b', host))
missing = [op for op in data['operations'] if op not in declared]
assert not missing, f'Update feature-map operation inventory: {missing}'
for operation in data.get('operationsRemovedWithTheJvm', []):
    assert operation not in data['operations'], f'{operation}: listed as both live and removed'

assert (root / data['acceptanceLedger']).is_file()

# The module inventory is the set of module directories that hold files.
registered = []
for entry in sorted(root.iterdir()):
    if not entry.is_dir() or entry.name.startswith('.'):
        continue
    if entry.name in {'vendored', 'output', 'tmp', 'tests'}:
        continue
    tracked = subprocess.run(
        ['git', 'ls-files', entry.name],
        cwd=root, capture_output=True, text=True, check=True,
    ).stdout.strip()
    if tracked:
        registered.append(entry.name)
assert data['modules'] == sorted(registered), 'Update registered module inventory'

print(
    f'Feature map valid: {len(ids)} tracked features ({len(data.get("removedWithTheJvm", []))} removed with the JVM), '
    f'{len(data["operations"])} current operations, {len(data.get("operationsRemovedWithTheJvm", []))} archived operations, {len(data["modules"])} modules'
)
