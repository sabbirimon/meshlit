#!/usr/bin/env python3
"""Verify the separate licence boundary, pinned imports and shared ABI limits.

The JVM layer is gone. The C header is now the single source of truth for
the ABI limits, and the Rust host must agree with it and with the JSON
contract.
"""
import hashlib
import json
import re
from pathlib import Path

root = Path(__file__).resolve().parents[1]
manifest = json.loads((root / 'docs/hyperl/ALPHA6_PROVENANCE.json').read_text())
assert manifest['upstreamCommit'] == 'c03a8590d959f5480c54efb4e3c3f87af6532e39'
for item in manifest['files']:
    data = (root / item['path']).read_bytes()
    assert hashlib.sha256(data).hexdigest() == item['sha256'], item['path']
    if item['path'].endswith(('.c', '.h')) and 'modifiedAfterPin' not in item:
        # A file with no recorded modification must stay byte-identical to
        # the upstream pin.
        assert item['sha256'] == item['upstreamSha256'], 'Modified pinned native ABI source'

module = root / 'core-hyperl'
for name in ['LICENSE', 'NOTICE', 'Apache-2.0.txt', 'LICENSE_HISTORY.md']:
    assert (module / name).read_bytes() == (module / 'src/main/assets/hyperl' / name).read_bytes(), name
assert 'Apache License' in (root / 'LICENSE').read_text()
assert 'LicenseRef-HyperL-Community-1.0' in (module / 'LICENSE').read_text()

contract = json.loads((module / 'contracts/hyperl-1.json').read_text())
header = (module / 'src/main/cpp/include/hyperl_contract.h').read_text()
host = (root / 'crates/meshlit-native/src/lib.rs').read_text()

symbols = {
    'maxInputs': 'MAX_INPUTS',
    'maxSteps': 'MAX_STEPS',
    'maxVectorElements': 'MAX_VECTOR_ELEMENTS',
    'maxRetainedElements': 'MAX_RETAINED_ELEMENTS',
    'cancellationInterval': 'CANCELLATION_INTERVAL',
}
for key, symbol in symbols.items():
    value = contract[key]
    assert re.search(r'#define HL_' + symbol + r' ' + str(value) + r'u\b', header)
    # The Rust host declares the same limit. Rust writes separators with
    # underscores, so compare the numbers rather than the text.
    declared = re.search(
        r'pub const ' + symbol + r': usize = ([\d_]+);', host
    )
    assert declared, f'{symbol} is not declared by the Rust host'
    assert int(declared.group(1).replace('_', '')) == value, symbol

for key, symbol in {'maxProgramChars': 'MAX_PROGRAM_CHARS', 'maxInputChars': 'MAX_INPUT_CHARS'}.items():
    assert re.search(r'#define HL_' + symbol + r' ' + str(contract[key]) + r'u\b', header)

for operation, meta in contract['operations'].items():
    assert re.search(r'#define HL_OPCODE_' + operation.upper() + r' ' + str(meta['opcode']) + r'\b', header)

print('HyperL alpha.6 provenance, offline notices and C/Rust limits match; no hardware claim')
