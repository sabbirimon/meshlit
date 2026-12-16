# SPDX-License-Identifier: Apache-2.0
"""Run a pinned Qwen model on a Mac CPU and a USB-attached Android CPU.
Run only on trusted test devices. Raw RPC stays on loopback for the test.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import socket
import subprocess as sp
import tempfile
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
SERVER = ROOT / "build/pipeline-host/bin/llama-server"
WORKER = ROOT / "build/r7-rpc/bin/ggml-rpc-server"
MODELS = ROOT / "app/src/main/assets/models"
MANIFEST = json.loads((MODELS / "bundled-model.json").read_text())
MODEL = MODELS / MANIFEST["filename"]


def sha(file):
    with file.open("rb") as src:
        return hashlib.file_digest(src, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--transport", type=int, required=True)
    parser.add_argument("--model", required=True)
    parser.add_argument("--layers", type=int, choices=range(1, 24), default=12)
    args = parser.parse_args()
    adb = ["adb", "-t", str(args.transport)]

    def call(*cmd):
        return sp.check_output(cmd, timeout=30, text=True).strip()

    def shell(*cmd):
        return call(*adb, "shell", *cmd)

    if not any(
        " usb:" in row and row.endswith("transport_id:" + str(args.transport))
        for row in call("adb", "devices", "-l").splitlines()
    ):
        raise RuntimeError("Specify the USB transport ID")
    if shell("getprop", "ro.product.model") != args.model or "arm64-v8a" not in shell(
        "getprop", "ro.product.cpu.abilist"
    ):
        raise ValueError("Wrong phone or ABI")
    if sha(MODEL) != MANIFEST["sha256"]:
        raise ValueError("Model digest mismatch")
    proof = {
        "model": MANIFEST["id"],
        "model_sha256": sha(MODEL),
        "mac_server": sha(SERVER),
        "android_rpc": sha(WORKER),
        "phone": args.model,
        "android": shell("getprop", "ro.build.version.release"),
        "transport": "USB ADB forward, loopback on both ends",
        "seed": 42,
        "prompt": "Once upon a time",
        "threads_per_device": 2,
        "phone_layers": args.layers,
    }

    def infer(folder, forwarded=None, ticks=None):
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        key = secrets.token_hex(32)
        args2 = [
            str(SERVER),
            "-m",
            str(MODEL),
            "--host",
            "127.0.0.1",
            "--port",
            str(port),
            "--no-ui",
            "--no-warmup",
            "--fit",
            "off",
            "-v",
            "-t",
            "2",
            "-c",
            "512",
            "--parallel",
            "1",
            "--no-repack",
            "--flash-attn",
            "off",
        ]
        if forwarded:
            args2 += [
                "--rpc",
                f"127.0.0.1:{forwarded}",
                "--device",
                "RPC0",
                "-ngl",
                str(args.layers),
                "--split-mode",
                "layer",
            ]
        else:
            args2 += ["--device", "none", "-ngl", "0"]

        def request(endpoint, data=None):
            req = urllib.request.Request(
                f"http://127.0.0.1:{port}/{endpoint}",
                headers={
                    "Authorization": "Bearer " + key,
                    "Content-Type": "application/json",
                },
                data=json.dumps(data).encode() if data else None,
            )
            with urllib.request.urlopen(req, timeout=75) as r:
                return json.loads(r.read(1048576))

        with (folder / "local.log").open("w+") as log:
            start = time.monotonic()
            with sp.Popen(
                args2, env={**os.environ, "LLAMA_API_KEY": key}, stdout=log, stderr=log
            ) as proc:
                try:
                    while True:
                        if proc.poll() is not None or time.monotonic() - start > 150:
                            log.seek(0)
                            raise RuntimeError(
                                "Startup failed: "
                                + log.read()[-700:].replace(key, "[redacted]")
                            )
                        try:
                            if request("health").get("status") == "ok":
                                break
                        except OSError:
                            pass
                        time.sleep(0.2)
                    ready = round(time.monotonic() - start, 3)
                    before = ticks() if ticks else None
                    result = request(
                        "completion",
                        dict(
                            prompt=proof["prompt"],
                            seed=42,
                            n_predict=32,
                            temperature=0,
                            cache_prompt=False,
                            stream=False,
                        ),
                    )
                    delta = ticks() - before if ticks else None
                    checks = []
                    for question, expected in [
                        ("7 + 8", "15"),
                        ("3 * 4", "12"),
                        ("14 - 7", "7"),
                    ]:
                        reply = request(
                            "chat/completions",
                            dict(
                                messages=[
                                    dict(
                                        role="user",
                                        content=f"What is {question}? Output just the number.",
                                    )
                                ],
                                temperature=0,
                                seed=42,
                                max_tokens=12,
                                stream=False,
                            ),
                        )
                        text = reply["choices"][0]["message"]["content"].strip()
                        checks.append(
                            dict(
                                question=question,
                                reply=text,
                                correct=text.rstrip(".") == expected,
                            )
                        )
                    log.seek(0)
                    detail = log.read()
                    if result["tokens_predicted"] != 32 or not result["content"]:
                        raise RuntimeError("Incomplete generation")
                    m = dict(
                        startup_seconds=ready,
                        sample=result["content"],
                        arithmetic=checks,
                        tokens=result["tokens_predicted"],
                        tokens_per_second=round(
                            result["timings"]["predicted_per_second"], 3
                        ),
                        reply_sha256=hashlib.sha256(
                            result["content"].encode()
                        ).hexdigest(),
                    )
                    if forwarded:
                        m["worker_cpu_ticks_during_generation"] = delta
                        m["placements"] = dict(
                            cpu=len(re.findall(r"assigned to device CPU", detail)),
                            rpc=len(re.findall(r"assigned to device RPC0", detail)),
                        )
                        if not (
                            delta > 0
                            and m["placements"]["rpc"] >= args.layers
                            and m["placements"]["cpu"] > 0
                            and f"127.0.0.1:{forwarded}] model buffer size" in detail
                        ):
                            raise RuntimeError(
                                "Unverified split "
                                + str(m["placements"])
                                + " "
                                + str(
                                    [
                                        l
                                        for l in detail.splitlines()
                                        if "model buffer size" in l
                                    ][:3]
                                )
                            )
                    return m
                finally:
                    proc.terminate()
                    try:
                        proc.wait(timeout=5)
                    except sp.TimeoutExpired:
                        proc.kill()

    with tempfile.TemporaryDirectory() as directory:
        folder = Path(directory)
        proof["local"] = infer(folder)
        tmp = shell("mktemp", "-d", "/data/local/tmp/mlrpc.XXXXXXXX")
        if not re.fullmatch("/data/local/tmp/mlrpc[.][a-zA-Z0-9]{8}", tmp):
            raise ValueError("Unexpected scratch path")
        exe = tmp + "/rpc"
        forward = worker = pid = None
        try:
            call(*adb, "push", str(WORKER), exe)
            if shell("sha256sum", exe).split()[0] != proof["android_rpc"]:
                raise ValueError("Worker digest mismatch")
            shell("chmod", "700", exe)
            phone_port = 40000 + secrets.randbelow(18000)
            worker = sp.Popen(
                [
                    *adb,
                    "shell",
                    "-T",
                    f"echo $$; exec {exe} -H 127.0.0.1 -p {phone_port} -t 2 -d CPU",
                ],
                stdout=sp.PIPE,
                stderr=sp.DEVNULL,
                text=True,
            )
            pid = int(worker.stdout.readline())
            time.sleep(1)
            if (
                worker.poll() is not None
                or shell("readlink", f"/proc/{pid}/exe") != exe
            ):
                raise RuntimeError("RPC worker failed to start")
            forward = int(
                call(*adb, "forward", "--no-rebind", "tcp:0", f"tcp:{phone_port}")
            )

            def ticks():
                stat = shell("cat", f"/proc/{pid}/stat").split()
                return int(stat[13]) + int(stat[14])

            proof["split"] = infer(folder, forward, ticks)
        finally:
            if forward:
                call(*adb, "forward", "--remove", f"tcp:{forward}")
            if worker and worker.poll() is None:
                if pid and shell("readlink", f"/proc/{pid}/exe") == exe:
                    shell("kill", "-TERM", str(pid))
                worker.wait(timeout=8)
            shell("rm", "-f", exe)
            shell("rmdir", tmp)
        proof["matching_output"] = (
            proof["local"]["reply_sha256"] == proof["split"]["reply_sha256"]
        )
        proof["worker_and_forward_removed"] = True
        proof["arithmetic_verified"] = all(
            row["correct"]
            for key in ("local", "split")
            for row in proof[key]["arithmetic"]
        )
        print(json.dumps(proof, indent=2))
        if not proof["arithmetic_verified"]:
            raise ValueError("Incorrect arithmetic")
        if not proof["matching_output"]:
            raise ValueError("Different generated text")


if __name__ == "__main__":
    main()
