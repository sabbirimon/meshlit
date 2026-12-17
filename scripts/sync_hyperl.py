"""Update the native desktop port from a pinned HyperL tree. No remote code execution."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PORT = 'docs/hyperl/PORT_PROVENANCE.json'
REV = 'core-hyperl/REVISION'
CPP = 'core-hyperl/src/main/cpp/'
MEM = 'crates/hyperl-memory/'
FILES = {'native/' + f: CPP + f for f in (
    'engine.c', 'kernels.c', 'kernels.h', 'include/hyperl_engine.h', 'engine_test.c')}
FILES.update({MEM + f: 'core-hyperl/' + MEM + f for f in ('src/lib.rs', 'Cargo.toml', 'Cargo.lock')})
# These have local ABI extensions or define the reviewed dependency/licence boundary.
REVIEW = ('LICENSE', 'native/cpu.c', 'native/include/hyperl.h',
          'native/include/hyperl_contract.h', MEM + 'Cargo.toml', MEM + 'Cargo.lock')
PATHS = [PORT, REV, *FILES.values()]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check(read):
    port = json.loads(read(PORT))
    pin = read(REV).decode().strip()
    require(re.fullmatch('[a-f0-9]{40}', pin) and pin == port['native']['revision'], 'Bad native pin')
    for dest in FILES.values():
        require(sha(read(dest)) == port['native']['hashes'][dest], 'Local change: ' + dest)
    return port


def update(read, git, revision, initial=False):
    require(re.fullmatch('[a-f0-9]{40}', revision), 'Use a full commit')
    old = json.loads(read(PORT)) if initial else check(read)
    if not initial:
        git('merge-base', '--is-ancestor', old['native']['revision'], revision)
    upstream = {}
    for src in sorted(set(FILES) | set(REVIEW)):
        obj = revision + ':' + src
        require(git('ls-tree', revision, '--', src).startswith(b'100644 blob '), 'Expected file: ' + src)
        require(int(git('cat-file', '-s', obj)) <= 1024 * 1024, 'Oversized: ' + src)
        upstream[src] = git('cat-file', 'blob', obj)
    reviewed = {src: sha(upstream[src]) for src in REVIEW}
    if not initial:
        require(reviewed == old['native']['reviewed'], 'Review upstream ABI, licence or dependencies first')
    files = {dest: upstream[src] for src, dest in FILES.items()}
    hashes = {dest: sha(data) for dest, data in files.items()}
    if not initial and hashes == old['native']['hashes']:
        return {}
    old['native'] = dict(revision=revision, hashes=hashes, reviewed=reviewed)
    for item in old['files']:
        if item['file'] in hashes:
            item['normalizedSha256'] = hashes[item['file']]
    files[PORT] = (json.dumps(old, indent=2, ensure_ascii=False) + '\n').encode()
    files[REV] = (revision + '\n').encode()
    return files


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--upstream', type=Path)
    p.add_argument('--revision')
    args = p.parse_args()
    def read(path):
        return (ROOT / path).read_bytes()
    def git(*cmd):
        return subprocess.check_output(['git', '-C', args.upstream, *cmd], timeout=30)
    if args.upstream:
        files = update(read, git, args.revision or git('rev-parse','HEAD').decode().strip())
        for path, data in files.items():
            require((ROOT / path).resolve() == ROOT / path, 'Unexpected link')
            (ROOT / path).write_bytes(data)
        print('Updated' if files else 'Already current')
    print(check(read)['native']['revision'])


if __name__ == '__main__':
    main()
