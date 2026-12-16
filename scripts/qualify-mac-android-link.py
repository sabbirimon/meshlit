# SPDX-License-Identifier: Apache-2.0
"""Run the same protected synthetic exchange directly and via imon.com.bd.
ADB only provisions the worker and a fresh invite. No ADB tunnel is used.
"""
import argparse
import hashlib
import ipaddress
import json
from pathlib import Path
import re
import secrets
import socket
import statistics
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--transport", required=True, type=int)
    parser.add_argument("--model", required=True)
    parser.add_argument("--wifi", required=True, type=ipaddress.IPv4Address)
    parser.add_argument(
        "--gateway",
        action="store_true",
        help="Also test the production imon.com.bd bridge",
    )
    parser.add_argument(
        "--cellular",
        action="store_true",
        help="With --gateway, require a separate cellular route on the phone. Never changes network settings.",
    )
    args = parser.parse_args()
    if args.cellular and not args.gateway:
        parser.error("--cellular requires --gateway")
    adb = ["adb", "-t", str(args.transport)]
    base = Path(__file__).resolve().parents[1] / "crates/meshlit-native/target"
    host = base / "release/meshlit-native"
    phone = base / "aarch64-linux-android/release/meshlit-native"

    def invoke(*cmd):
        return subprocess.check_output(cmd, timeout=25, text=True).strip()

    def shell(*cmd):
        return invoke(*adb, "shell", *cmd)

    def digest(file):
        return hashlib.sha256(file.read_bytes()).hexdigest()

    if args.model != shell("getprop", "ro.product.model"):
        raise ValueError("Incorrect phone")
    if str(args.wifi) != invoke("ipconfig", "getifaddr", "en0"):
        raise ValueError("Check Mac en0 address")

    def verify_cellular():
        route = shell("ip", "route", "get", "1.1.1.1")
        if not re.search(r"\bdev (?:rmnet|ccmni|wwan)[a-z0-9_]+\b", route) or shell(
            "ip", "route", "show", "dev", "wlan0"
        ):
            raise ValueError("Phone must be on cellular data with Wi-Fi disconnected")

    if args.cellular:
        verify_cellular()
    elif "dev wlan0 " not in shell("ip", "route", "get", str(args.wifi)):
        raise ValueError("Expected a direct Wi-Fi route")
    data = dict(
        model=args.model,
        android=shell("getprop", "ro.build.version.release"),
        host_sha256=digest(host),
        android_sha256=digest(phone),
        provisioning="USB ADB",
        protocol="Noise_NNpsk0_25519_ChaChaPoly_SHA256",
        operation="HyperL precise sum of 64 random bytes as F32",
        tests=[],
    )
    tmp = shell("mktemp", "-d", "/data/local/tmp/meshlink.XXXXXXXX")
    if not re.fullmatch(r"/data/local/tmp/meshlink\.[a-zA-Z0-9]{8}", tmp):
        raise RuntimeError("Unexpected temp directory")
    worker = tmp + "/worker"
    runtime = base.parents[2] / "build/companion-libs/arm64-v8a/libc++_shared.so"
    lib = tmp + "/libc++_shared.so"

    def test(gateway, negative=False):
        token = secrets.token_hex(16)
        with socket.socket() as sock:
            sock.bind((str(args.wifi), 0))
            address = "wan" if gateway else f"{args.wifi}:{sock.getsockname()[1]}"
        with subprocess.Popen(
            [host, "pair-test", "host", address],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        ) as server:
            try:
                server.stdin.write(token + "\n")
                server.stdin.close()
                time.sleep(3 if gateway else 0.5)
                if server.poll() is not None:
                    raise RuntimeError(server.stderr.read())
                client = subprocess.run(
                    [
                        *adb,
                        "shell",
                        "-T",
                        "LD_LIBRARY_PATH=" + tmp,
                        worker,
                        "pair-test",
                        "join",
                        address,
                    ],
                    input=(secrets.token_hex(16) if negative else token) + "\n",
                    capture_output=True,
                    text=True,
                    timeout=50,
                )
                if client.returncode and not negative:
                    raise RuntimeError(client.stderr)
                rc = server.wait(timeout=14)
                if negative:
                    if not (
                        rc
                        and client.returncode
                        and "Pairing failed" in server.stderr.read()
                        and "Pairing failed" in client.stderr
                    ):
                        raise RuntimeError("Incorrect rejection")
                    return {"transport": "direct Wi-Fi", "wrong_invite_rejected": True}
                if rc:
                    raise RuntimeError(server.stderr.read())
                result = json.loads(server.stdout.read())
                if (
                    result["verified"] != 5
                    or json.loads(client.stdout)["verified"] != 5
                ):
                    raise RuntimeError("Unverified exchange")
                result.update(
                    transport=(
                        "imon.com.bd WSS via same Wi-Fi" if gateway else "direct Wi-Fi"
                    ),
                    median_us=statistics.median(result["rtt_us"]),
                )
                return result
            finally:
                if server.poll() is None:
                    server.kill()

    try:
        invoke(*adb, "push", str(runtime), lib)
        if shell("sha256sum", lib).split()[0] != digest(runtime):
            raise RuntimeError("Runtime digest mismatch")
        invoke(*adb, "push", str(phone), worker)
        if shell("sha256sum", worker).split()[0] != data["android_sha256"]:
            raise RuntimeError("Bad digest")
        shell("chmod", "700", worker)
        cases = [] if args.cellular else [(False, False), (False, True)]
        for gateway, negative in cases + ([(True, False)] if args.gateway else []):
            result = test(gateway, negative)
            if args.cellular:
                verify_cellular()
                result["transport"] = "imon.com.bd WSS, Mac Wi-Fi to phone cellular"
            data["tests"].append(result)

    finally:
        shell("rm", "-f", worker, lib)
        shell("rmdir", tmp)
    data["temporary_files_removed"] = True
    print(json.dumps(data, indent=2))


if __name__ == "__main__":
    main()
