# SPDX-License-Identifier: Apache-2.0
"""Sample resident memory during the native two-model routing test on macOS.

Provide a trusted test binary beside the bundled llama-server and starter GGUF.
The second GGUF must be a distinct local model. Only direct worker RSS is
summed, including any shared pages counted in both processes.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time


def digest(path):
    with path.open("rb") as src:
        return hashlib.file_digest(src, "sha256").hexdigest()


def run(binary, second):
    start = time.monotonic()
    peak = samples = both = 0
    seen = set()
    name = "fleet::runtime_checks::switch_resident_models"
    with subprocess.Popen(
        [str(binary), "--ignored", "--exact", name],
        env={**os.environ, "MESHLIT_SECOND_GGUF": str(second)},
        stdout=subprocess.PIPE,
        text=True,
    ) as proc:
        try:
            while proc.poll() is None:
                if time.monotonic() - start > 300:
                    raise TimeoutError("Fleet exercise timed out")
                rows = subprocess.check_output(
                    ["ps", "-axo", "pid=,ppid=,rss=,comm="], text=True, timeout=5
                )
                servers = {}
                for line in rows.splitlines():
                    fields = line.split(None, 3)
                    if (
                        len(fields) == 4
                        and fields[1] == str(proc.pid)
                        and Path(fields[3]).name == "llama-server"
                    ):
                        servers[fields[0]] = int(fields[2])
                samples += 1
                seen.update(servers)
                if len(servers) == 2:
                    both += 1
                    peak = max(peak, sum(servers.values()))
                time.sleep(0.05)
            output = proc.stdout.read()
            if (
                proc.returncode
                or name + " ... ok" not in output
                or not both
                or len(seen) != 3
            ):
                raise RuntimeError(
                    f"Expected two concurrent workers and one reload. Saw {len(seen)} workers, {both} concurrent samples.\n{output[-800:]}"
                )
        finally:
            if proc.poll() is None:
                proc.kill()
    return dict(
        duration_s=round(time.monotonic() - start, 3),
        samples=samples,
        concurrent_samples=both,
        unique_workers=len(seen),
        highest_combined_rss_kib=peak,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("test_binary", type=Path)
    parser.add_argument("second_gguf", type=Path)
    parser.add_argument("--runs", type=int, choices=range(1, 11), default=3)
    args = parser.parse_args()
    binary = args.test_binary.resolve()
    second = args.second_gguf.resolve()
    starter = binary.parent / "qwen2.5-0.5b-instruct-q4_k_m.gguf"
    if starter.samefile(second):
        parser.error("Provide a distinct second GGUF")
    print(
        json.dumps(
            dict(
                system=(
                    "Intel macOS"
                    if os.uname().sysname == "Darwin" and os.uname().machine == "x86_64"
                    else os.uname().machine
                ),
                workers="llama-server child processes only, summed RSS sampled at 50 ms plus ps overhead",
                sha256={
                    f.name: digest(f)
                    for f in [starter, second, binary.parent / "llama-server"]
                },
                runs=[run(binary, second) for _ in range(args.runs)],
            ),
            indent=2,
        )
    )
