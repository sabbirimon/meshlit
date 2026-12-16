# MeshLit wireless pairing on the AQUOS R7 and Intel Mac
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: Android/shared reference; desktop ports have separate acceptance. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

16 December 2026 · Native preview after desktop-2026.12.16.1 · Android 14 A202SH and Intel macOS 15.8.3. The released desktop ZIPs predate this check.

## Saved peers and independent answers · 16 December 2026

[Setup guide](DESKTOP_RELEASE.md) · [Native implementation](https://github.com/sabbirimon/meshlit/commit/9068ed16037bf1460f65d20e6d1d96e5492f0324) · [Raw pairing results](desktop/evidence/r7-paired-20261216.json)

The new Android ARM64 and Intel macOS preview keeps one optional pairing per app profile. To pair, select **Remember this peer** on both sides. Each person chooses their own local passphrase of at least 12 characters. The host generates a separate random credential inside the authenticated connection. An old invite alone cannot unlock the saved peer. The profile stores an encrypted credential and the original host or joiner role. The record uses a random salt, PBKDF2-HMAC-SHA256 with 600,000 iterations, and ChaCha20-Poly1305. Use a strong unique passphrase. A copied record permits offline guessing. Losing the passphrase requires forgetting and pairing again. Forget deletes this device’s copy. It cannot remotely delete another copy or invalidate backups.

After reopening, choose the route and unlock each device. **Reconnect** optionally retries a synthetic check after transient network errors with delays of one, two and four seconds. A new handshake is required for each attempt. Initial enrollment, incorrect credentials and model prompts are not automatically retried. This is foreground recovery, without a permanent listener, automatic network switching or background authorization.

**Two-model answer** uses the current local model on each device. The host sends one question of at most 240 UTF-8 bytes. Each device runs its own inference in parallel, capped at 64 generated tokens. The remote answer is limited to 448 UTF-8 bytes. Only the host sees the comparison. No history, tools, model keys or weights pass through the gateway. When replies differ both are displayed. Matching text does not guarantee a correct answer.

On the R7, the saved pairing survived an app restart and an APK update. With the joiner deliberately started before the host, the phone succeeded on attempt three. The Mac qualification host verified five sums on enrollment and five on reconnect. A first reviewer design replaced the phone’s correct 15 with 11. After switching to independent generation, both models answered all four short questions correctly. This is a small interaction test, not a quality benchmark. The temporary pairing was forgotten after testing. The Mac side used the native qualification example and a loopback Qwen process. The Android side used the installed UI.

### Separate-network result

The [R7 and a GitHub-hosted Linux runner](https://github.com/sabbirimon/meshlit/actions/runs/49792244874) exchanged five correct HyperL sums through imon.com.bd over two different internet connections. Median round trip was **405.161 ms**, range 400.196–420.258 ms. [Measured microseconds](desktop/evidence/r7-linux-wan-20261216.json). The runner generated a temporary invitation and encrypted it for the test operator. The phone joined from its Settings panel. This test grants no lasting access.

The R7 reported LTE but had no default data route during a separate cellular attempt. Wi-Fi was restored. Mac-to-R7 cellular handoff, prolonged disconnections, multiple saved peers and simultaneous jobs remain open.

### Real USB model split

The following developer measurements use one pinned Qwen2.5 0.5B Q4_K_M model, two threads per device, 32 greedy output tokens and three arithmetic prompts. Mac CPU layers and Android CPU layers ran through the pinned llama.cpp runtime. A temporary ADB forward connected loopback sockets. This raw RPC worker is only for trusted test hosts and phones. Do not expose it to a LAN or the public gateway. The app does not install an RPC service.

| R7 layers and raw evidence | Mac only, tokens/s | Split, tokens/s | Split startup | Exact 32-token text | Arithmetic |
|---|---:|---:|---:|---|---|
| [4](desktop/evidence/r7-layers-4-20261216.json) | 36.52 | 16.71 | 5.32 s | Yes | 3/3 |
| [12](desktop/evidence/r7-layers-12-20261216.json) | 36.72 | 17.88 | 7.95 s | No | 3/3 |
| [20](desktop/evidence/r7-layers-20-20261216.json) | 36.52 | 18.99 | 11.04 s | No | 3/3 |

All three runs showed both placements, phone model allocation and rising worker CPU counters during decoding. The worker and tunnel were removed each time. The script fails the exact-text gate on different output even if all arithmetic answers pass. Keep this model local for speed on this Mac. No oversized-model claim follows. The follow-up below checks repeatability and isolates the first difference.

Use the pinned vendor checkout, Python 3.11+, Android NDK 28.2.13676358 and a trusted ARM64 phone. Substitute the current USB transport number. The script emits JSON on stdout before reporting any generation mismatch.

```sh
python3 scripts/build-pipeline-native.py --jobs 7
python3 scripts/build-pipeline-native.py --android --proof-worker --ndk "$ANDROID_NDK_HOME"
python3 scripts/qualify-r7-layers.py --transport 12 --model A202SH --layers 4
cargo build --release --locked --manifest-path crates/meshlit-desktop/Cargo.toml --example qualify_peer
```

For manual pairing automation, the example reads a JSON array via a private stdin pipe in the order route, operation, temporary record path, local passphrase, initial invitation, local port and local bearer. Use `wan` or a private socket address and `remember`, `resume` or `team`. Supply only test credentials. Keep secrets out of command arguments, logs, tracked files and public artifacts. For the one-shot CI check push a disposable `qualify/wan-*` branch with the tester's base64 PEM public encryption key as the only commit body. Decrypt the sealed invite locally with RSA-OAEP SHA-256 and join the waiting runner. Remove the test key and branch after use.

### Repeated decoding and the first different token

The same binaries ran the same greedy prompt again. Each configuration generated an initial response, three warm responses with prompt caching disabled, and a separate top-two probability trace. All five returned the same token IDs within each configuration. Each row pairs its own Mac baseline with a split run. The figures below are medians of the three timed warm runs. Background activity varied, so compare within a row.

| Phone layers and raw trace | Mac tokens/s | Split tokens/s | First different token, starting at 1 |
|---|---:|---:|---|
| [4](desktop/evidence/warm-4-20261216.json) | 34.02 | 15.73 | All 32 matched |
| [12](desktop/evidence/warm-12-20261216.json) | 25.42 | 16.78 | 8 · Mac chose “who”, split chose “.” |
| [20](desktop/evidence/warm-20-20261216.json) | 25.82 | 17.19 | 27 · Mac chose “he”, split chose “John” |

At both differences, the same two tokens led the ranking in opposite orders. Their absolute log probability gaps were below 0.09. This identifies where generation changed. It does not identify the kernel responsible. The exact-match check still fails for both splits. Compare intermediate activations with matched kernels next. Repeat with `--warm-runs 3` on the qualification command above.

### Two local models on Intel Mac

The [three-run memory trace](desktop/evidence/warm-fleet-20261216.json) uses the paired preview’s extracted server and starter Qwen 0.5B with a separate 1.5B Q4_K_M file. The Rust integration test loaded both, routed a programming follow-up, simulated inactivity, reloaded the parked model and switched back. Each run observed two simultaneous server processes and a third process after reload. The highest combined RSS sampled in each run was 1,933,896, 1,933,932 and 1,935,300 KiB respectively (about 1.85 GiB). RSS can count shared pages twice and miss short spikes. It excludes the desktop client. These tests exercise residency and sequential routing, not concurrent long generations or a minimum RAM recommendation.

To reproduce on Intel macOS, extract the preview and copy the trusted test executable beside the extracted server and starter in a temporary directory outside the app bundle. Use a trusted second model and compare the recorded hashes. The sampler waits 50 ms between process snapshots, plus the time taken by `ps`.

```sh
cargo test --locked --manifest-path crates/meshlit-desktop/Cargo.toml --lib --no-run
python3 scripts/measure-fleet-rss.py "$TEST_BINARY" "$SECOND_GGUF" --runs 3
```

### Paired preview checksums

[Download the paired preview](https://github.com/sabbirimon/meshlit/releases/tag/peers-2026.12.16). Use these hashes for this release only. The final section below preserves earlier internal checksums for comparison.

```
b97d6978f9eeee1be7d2973bf31801bca41bce65d443b5917a2ae248a8802191  MeshLit-Desktop-macOS-Intel.zip
2ae6a4046da11ef66980f7dee5653c7c2cf0cf6b3e879ccd0345b1c9426a5c49  MeshLit-Paired-arm64.apk
```

## Earlier one-shot pairing checks

Open **Settings → Pair devices** in the new standalone app. Choose the same route on both devices. **Same Wi-Fi** connects directly to the host's private IPv4 address and port, for example `192.168.1.10:45080`. **WAN gateway** uses outbound secure WebSockets to `imon.com.bd/api/meshlit/link/v1`. It does not require opening an inbound internet port. Both modes are opt-in.

1. On the first device choose Host → Create invite. Share the two lines privately as one 32-character lowercase string. Keep Settings open.
2. Within 75 seconds, choose Join on the second device, enter the invitation and press Join and test. For Wi-Fi use the host address on both sides.
3. Wait for 5/5 on both devices. The host displays the median round trip. A failed connection needs a new invitation. If direct mode fails, check device isolation and local firewall permissions. The app never changes firewall rules or silently uses the relay.

The host generates the invitation locally. The gateway receives a separately derived room identifier, endpoint network metadata and ciphertext. The invitation authenticates a Noise NNpsk0 handshake. This proves possession, not a person's identity. Share it only with the intended peer. The relay admits two native clients, limits upgrades by IP and rejects frames at the 90-second deadline and schedules room closure. Each direction is limited to eight binary frames up to 512 bytes each. The Worker has no message database. Ordinary infrastructure logs can still contain connection metadata.

In the first build pairing meant a short connection test with five randomly generated vectors. It grants no account access, shell, file transfer, trusted device entry or ongoing control. Public gateway deployment [cc62a8d](https://github.com/sabbirimon/sabbirimon/commit/cc62a8d) passed 1,210 Node tests including invalid upgrades and payload bounds. The Worker uses [Durable Object WebSockets](https://developers.cloudflare.com/durable-objects/best-practices/websockets/) and a [rate limit binding](https://developers.cloudflare.com/workers/runtime-apis/bindings/rate-limit/).

## Measured results

| Mac host → phone worker | Verified | Median round trip | Range |
|---|---:|---:|---:|
| Private IPv4 over Wi-Fi | 5/5 | 182.692 ms | 56.587–454.642 ms |
| imon.com.bd gateway | 5/5 | 379.813 ms | 269.939–581.363 ms |
| Gateway joined from the installed Android Settings UI | 5/5 | 345.324 ms | 321.614–400.310 ms |

[Raw CLI measurements and executable hashes](desktop/evidence/r7-wireless-20261216.json) · [R7 UI run in microseconds](desktop/evidence/r7-gateway-ui-20261216.json) · [Separate GPU and USB projection checks](https://github.com/sabbirimon/HyperL/blob/a79acab/docs/R7_MAC_QUALIFICATION.md)

The Mac sent 64 random bytes per request. The phone converted them to F32 and computed a precise sum with MeshLit's embedded HyperL API. The Mac checked each reply against an independent integer sum. The timer excludes pairing, USB setup and UI entry. USB ADB provisioned the native test program and invitation, with no port tunnel. Wrong invitations failed on both peers in the direct test. Temporary files were removed. Earlier ICMP probes had losses and much higher latency. Five short samples are insufficient for a service guarantee.

For this initial test both devices used the same Wi-Fi, including the round trips to the real public gateway. Later pairing and cross-network evidence appears above. The standalone pairing UI is distinct from the earlier Android WebRTC, Studio and layer-worker systems. Android Wireless Debugging is not required for app-to-app use.

## Live gateway limits

A separate Mac-only check against the public endpoint returned HTTP 409 for a join without a host and a third peer. Leaving one side propagated the disconnect. The idle socket closed after 94.12 seconds including alarm scheduling and network time. Clients should use the stated deadline, not depend on socket closure. The installed R7 APK SHA-256 matched the packaged file. Android Wireless Debugging appeared intermittently and was not used to carry the compute requests.

## Chat and decision engine

The R7 app's Qwen model answered an arithmetic question from the chat screen. Android reported 203 ms for the final cold activity launch, excluding model preparation. The composer now stays above the keyboard. The Intel Mac archive passed extraction, ad hoc signature verification and a real offline reply.

The integrated Mac test loaded Qwen 2.5 0.5B and 1.5B, routed a programming question and follow-up, simulated idle time, verified background unload and reload and switched models. A low-memory rejection during retesting exposed an overly conservative compressed-page estimate. On macOS the loader now checks pressure and accounts for used memory once under normal pressure. It retains the 1.5 GiB reserve and 512 MiB per-load allowance. Worker count remains limited to four and scales down with CPU and RAM. All 13 library tests including real-model integration passed after the fix. The prior two-server stress run sampled peak RSS after replies of 580.0 and 946.6 MiB for the 0.5B and 0.6B models respectively, ten nonempty replies each. Those samples are neither OS peak allocations nor the memory footprint of the 1.5B routing test.

[llama-swap](https://github.com/mostlygeek/llama-swap) informed the model life cycle and [vLLM Semantic Router](https://github.com/vllm-project/semantic-router) informed the separation of intent from selection. Selected only bypasses classification. Auto handles obvious roles and short follow-ups locally. For ambiguous general requests, opt in to a bounded local classifier using a resident General model. No tool or permission decisions come from this classifier. Idle unload applies only to background models. File size and modification time are rechecked on wake, not a cryptographic attestation.

## Reproduce and extend

Build with current stable Rust (tested 1.100), Android NDK 28.2.13676358, cargo-ndk and the bundled arm64 C++ runtime staged as in the Android packaging guide. Use a connected test phone and substitute the selected USB transport. Omit `--gateway` to keep the exchange on Wi-Fi.

```sh
cargo test --locked --manifest-path crates/meshlit-native/Cargo.toml
cargo test --locked --manifest-path crates/meshlit-desktop/Cargo.toml
cargo build --locked --release --manifest-path crates/meshlit-native/Cargo.toml --bin meshlit-native
(cd crates/meshlit-native && cargo ndk -t arm64-v8a -P 28 build --locked --release --bin meshlit-native)
python3 scripts/qualify-mac-android-link.py --transport 4 --model A202SH --wifi "$(ipconfig getifaddr en0)" --gateway
```

These earlier one-shot qualification builds used Android development signing and Mac ad hoc signing. The following hashes identify only those earlier builds.

```
0480c5cccc9f4cf55149eb30061039ed1978515c42a93b1415903efc3db6270d  MeshLit-Desktop-macOS-Intel.zip
8dc7b1696befe5f1c134f3e389d0b9d1749e7fcf864dc3e8a3d6e80ccff48843  MeshLit-Pair-arm64.apk
```
